use super::{MAX_ENTRIES, Work, invalid, storage, token};
use crate::Result;
use quick_xml::{
    Reader,
    escape::resolve_predefined_entity,
    events::{BytesStart, Event},
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, Read};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Entry {
    pub(super) id: String,
    pub(super) reference: Option<String>,
    pub(super) name: String,
    pub(super) summary: String,
    pub(super) maintainer: String,
    pub(super) version: String,
    pub(super) aliases: Vec<String>,
    pub(super) extends: Vec<String>,
}

pub(super) fn valid_id(id: &str) -> bool {
    let mut parts = id.split('.');
    let last = parts.next_back().unwrap_or_default();
    let valid = |part: &str, dash| {
        part.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || (dash && c == '-'))
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || (dash && b == b'-'))
    };
    id.len() <= 255
        && parts.clone().count() >= 2
        && parts.all(|part| valid(part, false))
        && valid(last, true)
}

pub(super) fn reference<'a>(value: &'a str, arch: &str) -> Option<(&'a str, &'a str)> {
    let mut parts = value.split('/');
    let (Some("app"), Some(id), Some(actual), Some(branch), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return None;
    };
    (valid_id(id) && arch == actual && token(branch)).then_some((id, branch))
}

#[derive(Default)]
struct Component {
    entry: Entry,
    bundles: Vec<String>,
}

fn attr(tag: &BytesStart<'_>, key: &str) -> Result<Option<String>> {
    tag.try_get_attribute(key)
        .map_err(|_| invalid())?
        .map(|a| {
            let value = a
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map_err(|_| invalid())?;
            Ok(value[..value.floor_char_boundary(1024)].to_owned())
        })
        .transpose()
}

fn discard(component: &mut Option<Component>, reason: &'static str) {
    component.take();
    tracing::debug!(reason, "AppStream component discarded");
}

fn append(output: &mut Option<String>, part: &str, component: &mut Option<Component>) {
    if let Some(text) = output {
        if text.len() + part.len() > 4096 {
            *output = None;
            discard(component, "field_size");
        } else {
            text.push_str(part);
        }
    }
}

fn add(values: &mut Vec<String>, text: &str) -> Result<()> {
    if values.len() >= 32 {
        return Err(invalid());
    }
    values.push(text.to_owned());
    Ok(())
}

struct Element {
    name: Vec<u8>,
    text: Option<String>,
}

fn field(path: &[Element], end: &[u8], tag: &BytesStart<'_>) -> Result<bool> {
    let at = |depth: usize, name: &[u8]| path.get(depth).is_some_and(|item| item.name == name);
    if !at(1, b"component") {
        return Ok(false);
    }
    match (path.len(), end) {
        (2, b"name" | b"summary" | b"developer_name") => Ok(attr(tag, "xml:lang")?.is_none()),
        (2, b"bundle") => Ok(attr(tag, "type")?.as_deref() == Some("flatpak")),
        (2, b"id" | b"extends") => Ok(true),
        (3, b"id") if at(2, b"provides") => Ok(true),
        (3, b"name") if at(2, b"developer") => Ok(attr(tag, "xml:lang")?.is_none()),
        _ => Ok(false),
    }
}

fn display(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || c.is_whitespace())
        .filter(|c| !matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('<', "‹")
        .replace('>', "›")
}

fn finish(element: Element, path: &[Element], component: &mut Component) -> Result<()> {
    let Some(text) = element.text else {
        return Ok(());
    };
    let text = text.trim();
    let entry = &mut component.entry;
    match (path.len(), element.name.as_slice()) {
        (2, b"id") if entry.id.is_empty() => entry.id = text.into(),
        (2, b"id") => return Err(invalid()),
        (2, b"name") => entry.name = display(text).chars().take(200).collect(),
        (2, b"summary") => entry.summary = display(text).chars().take(600).collect(),
        (2, b"bundle") => add(&mut component.bundles, text)?,
        (2, b"extends") if valid_id(text) => add(&mut entry.extends, text)?,
        (3, b"id") if valid_id(text) => add(&mut entry.aliases, text)?,
        (2, b"developer_name") | (3, b"name") => {
            entry.maintainer = display(text).chars().take(200).collect();
        }
        _ => (),
    }
    Ok(())
}

fn publish(
    component: Component,
    arch: &str,
    entries: &mut Vec<Entry>,
    keys: &mut HashMap<String, usize>,
) -> Result<()> {
    let Component { entry, bundles } = component;
    if !valid_id(&entry.id) || entry.name.is_empty() {
        return Ok(());
    }

    let mut insert = |entry: Entry| {
        let key = entry.reference.as_ref().unwrap_or(&entry.id);
        if let Some(&previous) = keys.get(key) {
            // Exact replays are harmless. Conflicting definitions of a
            // reference would make choosing between them order-dependent.
            return if entries[previous] == entry {
                Ok(())
            } else {
                Err(invalid())
            };
        }
        if entries.len() >= MAX_ENTRIES {
            return Err(invalid());
        }
        keys.insert(key.clone(), entries.len());
        entries.push(entry);
        Ok(())
    };
    if bundles.is_empty() {
        return insert(entry);
    }
    let mut unique_bundles = HashSet::new();
    for bundle in &bundles {
        if let Some((id, _)) = reference(bundle, arch)
            .filter(|(id, _)| *id == entry.id || entry.id.strip_suffix(".desktop") == Some(*id))
        {
            if !unique_bundles.insert(bundle) {
                return Err(invalid());
            }
            let mut entry = entry.clone();
            entry.id = id.into();
            entry.reference = Some(bundle.clone());
            insert(entry)?;
        }
    }
    Ok(())
}

// quick-xml accumulates a complete event before returning it. Limit that
// allocation separately from the decoded size of the document.
const EVENT_LIMIT: usize = 1024 * 1024;

struct EventReader<'a, 'w, R> {
    input: R,
    remaining: usize,
    work: &'a Work<'w>,
}

impl<R: BufRead> Read for EventReader<'_, '_, R> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let size = self.fill_buf()?.read(output)?;
        self.consume(size);
        Ok(size)
    }
}

impl<R: BufRead> BufRead for EventReader<'_, '_, R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.work
            .poll()
            .map_err(|_| io::Error::other("AppStream interrupted"))?;
        let input = self.input.fill_buf()?;
        if self.remaining == 0 && !input.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "XML event exceeds limit",
            ));
        }
        Ok(&input[..input.len().min(self.remaining)])
    }

    fn consume(&mut self, size: usize) {
        self.remaining -= size;
        self.input.consume(size);
    }
}

pub(super) fn parse(input: impl BufRead, arch: &str, work: &Work) -> Result<Vec<Entry>> {
    let mut reader = Reader::from_reader(EventReader {
        input,
        remaining: EVENT_LIMIT,
        work,
    });
    let mut event_bytes = Vec::new();
    reader.config_mut().expand_empty_elements = true;
    reader.config_mut().check_comments = true;
    let mut stack = Vec::<Element>::new();
    let mut component = None::<Component>;
    let mut entries = Vec::new();
    let mut keys = HashMap::new();
    let mut root = false;
    loop {
        work.poll()?;
        reader.get_mut().remaining = EVENT_LIMIT;
        event_bytes.clear();
        let event = reader.read_event_into(&mut event_bytes);
        work.poll()?;
        let event = event.map_err(|error| {
            let reason = match &error {
                quick_xml::Error::Io(error) if error.kind() == io::ErrorKind::InvalidData => {
                    "stream_rejected"
                }
                quick_xml::Error::Io(error) => {
                    tracing::debug!(reason = "storage_read", "AppStream XML rejected");
                    return storage(io::Error::from(error.kind()));
                }
                _ => "syntax",
            };
            tracing::debug!(reason, "AppStream XML rejected");
            invalid()
        })?;
        match event {
            Event::Start(tag) => {
                let name = tag.name().as_ref().as_bytes().to_vec();
                if stack.len() >= 32 || name.len() > 128 {
                    return Err(invalid());
                }
                if stack.is_empty() {
                    if root || name != b"components" {
                        return Err(invalid());
                    }
                    root = true;
                }
                if name == b"component" && stack.len() == 1 {
                    let kind = attr(&tag, "type")?;
                    component = matches!(kind.as_deref(), Some("desktop-application" | "desktop"))
                        .then(Component::default);
                }
                let text = if component.is_some() && field(&stack, &name, &tag)? {
                    Some(String::new())
                } else {
                    None
                };
                if name == b"release"
                    && stack.len() == 3
                    && stack[2].name == b"releases"
                    && let Some(current) = &mut component
                    && current.entry.version.is_empty()
                    && let Some(version) = attr(&tag, "version")?
                {
                    current.entry.version = display(&version).chars().take(120).collect();
                }
                stack.push(Element { name, text });
            }
            Event::End(_) => {
                let element = stack.pop().ok_or_else(invalid)?;
                if stack.len() == 1 && element.name == b"component" {
                    if let Some(component) = component.take() {
                        publish(component, arch, &mut entries, &mut keys)?;
                    }
                } else if let Some(current) = &mut component
                    && finish(element, &stack, current).is_err()
                {
                    discard(&mut component, "field_cardinality");
                }
            }
            Event::Text(text) => {
                if let Some(item) = stack.last_mut().filter(|item| item.text.is_some()) {
                    append(&mut item.text, &text.xml10_content(), &mut component);
                } else if stack.is_empty() && !text.xml10_content().trim().is_empty() {
                    return Err(invalid());
                }
            }
            Event::CData(_) | Event::GeneralRef(_) if stack.is_empty() => return Err(invalid()),
            Event::CData(text) => {
                if let Some(item) = stack.last_mut().filter(|item| item.text.is_some()) {
                    append(&mut item.text, &text.xml10_content(), &mut component);
                }
            }
            Event::GeneralRef(entity) => {
                let mut buf = [0; 4];
                let value = if let Some(ch) = entity.resolve_char_ref().map_err(|_| invalid())? {
                    ch.encode_utf8(&mut buf)
                } else {
                    resolve_predefined_entity(&entity.xml10_content()).ok_or_else(invalid)?
                };
                if let Some(item) = stack.last_mut() {
                    append(&mut item.text, value, &mut component);
                }
            }
            Event::DocType(_) => return Err(invalid()),
            Event::Eof if root && stack.is_empty() => return Ok(entries),
            Event::Eof => return Err(invalid()),
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn accepts_cdata_in_app_fields_and_rejects_it_outside_the_root() {
        let stop = std::sync::atomic::AtomicBool::new(false);
        let work = Work::new(&stop, 5);
        let app = b"<components><component type='desktop'><id>org.example.App</id><name><![CDATA[Editor & viewer]]></name></component></components>";
        let entries = parse(&app[..], "x86_64", &work).unwrap();
        assert_eq!(entries[0].id, "org.example.App");
        assert_eq!(entries[0].name, "Editor & viewer");
        let outside = b"<![CDATA[Editor]]><components/>";
        assert!(parse(&outside[..], "x86_64", &work).is_err());
    }

    use super::*;
    use crate::{Kind, flatpak::STEP};
    use std::{
        io::BufReader,
        sync::atomic::{AtomicBool, Ordering},
        time::Instant,
    };

    #[test]
    fn rejects_malformed_attributes_and_recovers_after_invalid_components() {
        let cancel = AtomicBool::new(false);
        let work = Work::new(&cancel, 5);
        for component in ["<component type=desktop/>", "<component type='&unknown;'/>"] {
            let document = format!("<components>{component}</components>");
            assert_eq!(
                parse(document.as_bytes(), "x86_64", &work)
                    .unwrap_err()
                    .kind,
                Kind::Invalid,
                "{component}"
            );
        }
        let document = "<components>
          <component type='desktop'><id>org.example.One</id><id>org.example.Two</id><name>Ambiguous</name></component>
          <component type='desktop'><id>org.example.Unnamed</id></component>
          <component type='desktop'>
            <id>org.example.Valid</id><name>Editor</name><name xml:lang='fr'>Éditeur</name>
            <developer><name>Example Team</name><name xml:lang='fr'>Équipe</name></developer>
            <provides><id>unsupported</id><id>org.example.Previous</id></provides>
          </component>
        </components>";
        let entries = parse(document.as_bytes(), "x86_64", &work).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "org.example.Valid");
        assert_eq!(entries[0].name, "Editor");
        assert_eq!(entries[0].maintainer, "Example Team");
        assert_eq!(entries[0].aliases, ["org.example.Previous"]);
    }

    struct CancelOnSecondChunk<'a> {
        cancel: &'a AtomicBool,
        first: Option<&'static [u8]>,
    }

    impl Read for CancelOnSecondChunk<'_> {
        fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
            if let Some(mut first) = self.first.take() {
                return first.read(output);
            }
            self.cancel.store(true, Ordering::Release);
            (&b"end of large event</description></components>"[..]).read(output)
        }
    }

    #[test]
    fn observes_cancellation_during_a_single_xml_event() {
        let cancel = AtomicBool::new(false);
        let work = Work::new(&cancel, 5);
        let input = BufReader::new(CancelOnSecondChunk {
            cancel: &cancel,
            first: Some(b"<components><description>start of large event "),
        });
        assert_eq!(
            parse(input, "x86_64", &work).unwrap_err().kind,
            Kind::Cancelled
        );
    }

    #[test]
    fn discards_oversized_component_and_identical_duplicates() {
        let cancel = AtomicBool::new(false);
        let work = Work::new(&cancel, 5);
        let valid =
            "<component type='desktop'><id>org.example.Valid</id><name>Valid</name></component>";
        let xml = format!(
            "<components><component type='desktop'><id>org.example.Excess</id><name>{}</name></component><component type='desktop'><id>org.example.Cardinality</id><name>Too Many Aliases</name><provides>{}</provides></component>{valid}{valid}</components>",
            "a".repeat(4097),
            "<id>org.example.Provider</id>".repeat(33),
        );
        let entries = parse(xml.as_bytes(), "x86_64", &work).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "org.example.Valid");

        let conflicting = valid.replace("<name>Valid</name>", "<name>Other</name>");
        let xml = format!("<components>{valid}{conflicting}</components>");
        assert_eq!(
            parse(xml.as_bytes(), "x86_64", &work).unwrap_err().kind,
            Kind::Invalid
        );
    }

    #[test]
    fn preserves_storage_failure_from_underlying_reader() {
        struct Unreadable;
        impl Read for Unreadable {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::from_raw_os_error(nix::libc::EIO))
            }
        }

        let cancel = AtomicBool::new(false);
        let work = Work::new(&cancel, 5);
        assert_eq!(
            parse(BufReader::new(Unreadable), "x86_64", &work)
                .unwrap_err()
                .kind,
            Kind::Storage
        );
    }

    #[test]
    fn rejects_excessive_event_size_depth_and_entries() {
        let cancel = AtomicBool::new(false);
        let work = Work::new(&cancel, 5);
        let event = format!(
            "<components><!--{}--></components>",
            "x".repeat(EVENT_LIMIT)
        );
        let nested = format!(
            "<components>{}{}</components>",
            "<a>".repeat(32),
            "</a>".repeat(32)
        );
        let mut components = String::from("<components>");
        for n in 0..=MAX_ENTRIES {
            use std::fmt::Write as _;
            write!(components, "<component type='desktop'><id>org.example.App{n}</id><name>Example</name></component>").unwrap();
        }
        components.push_str("</components>");
        for xml in [event, nested, components] {
            assert_eq!(
                parse(xml.as_bytes(), "x86_64", &work).unwrap_err().kind,
                Kind::Invalid
            );
        }

        let elapsed = Work {
            cancel: &cancel,
            at: Instant::now() - STEP,
        };
        assert_eq!(
            parse(&b"<components/>"[..], "x86_64", &elapsed)
                .unwrap_err()
                .kind,
            Kind::Timeout
        );
    }
}
