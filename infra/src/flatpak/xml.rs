use super::{MAX_ENTRIES, Work, invalid, token};
use crate::Result;
use quick_xml::{
    Reader,
    escape::resolve_predefined_entity,
    events::{BytesStart, Event},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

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
            if a.value.len() > 1024 {
                return Err(invalid());
            }
            a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map(|value| value.into_owned())
                .map_err(|_| invalid())
        })
        .transpose()
}

fn append(text: &mut String, part: &str) -> Result<()> {
    if text.len() + part.len() > 4096 {
        return Err(invalid());
    }
    text.push_str(part);
    Ok(())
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
    keys: &mut HashSet<String>,
) -> Result<()> {
    let Component { entry, bundles } = component;
    if !valid_id(&entry.id) || entry.name.is_empty() {
        return Ok(());
    }

    let mut insert = |entry: Entry| {
        let key = entry.reference.as_ref().unwrap_or(&entry.id);
        if entries.len() >= MAX_ENTRIES || !keys.insert(key.clone()) {
            return Err(invalid());
        }
        entries.push(entry);
        Ok(())
    };
    if bundles.is_empty() {
        return insert(entry);
    }
    for bundle in bundles {
        if let Some((id, _)) = reference(&bundle, arch)
            .filter(|(id, _)| *id == entry.id || entry.id.strip_suffix(".desktop") == Some(*id))
        {
            let mut entry = entry.clone();
            entry.id = id.into();
            entry.reference = Some(bundle);
            insert(entry)?;
        }
    }
    Ok(())
}

pub(super) fn parse(bytes: &[u8], arch: &str, work: &Work) -> Result<Vec<Entry>> {
    let mut reader = Reader::from_str(std::str::from_utf8(bytes).map_err(|_| invalid())?);
    reader.config_mut().expand_empty_elements = true;
    let mut stack = Vec::<Element>::new();
    let mut component = None::<Component>;
    let mut entries = Vec::new();
    let mut keys = HashSet::new();
    let mut root = false;
    loop {
        work.poll()?;
        match reader.read_event().map_err(|_| invalid())? {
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
                } else if let Some(component) = &mut component {
                    finish(element, &stack, component)?;
                }
            }
            Event::Text(text) => {
                if let Some(output) = stack.last_mut().and_then(|item| item.text.as_mut()) {
                    append(output, &text.xml10_content())?;
                } else if stack.is_empty() && !text.xml10_content().trim().is_empty() {
                    return Err(invalid());
                }
            }
            Event::CData(text) => {
                if let Some(output) = stack.last_mut().and_then(|item| item.text.as_mut()) {
                    append(output, &text.xml10_content())?;
                }
            }
            Event::GeneralRef(entity) => {
                let mut buf = [0; 4];
                let value = if let Some(ch) = entity.resolve_char_ref().map_err(|_| invalid())? {
                    ch.encode_utf8(&mut buf)
                } else {
                    resolve_predefined_entity(&entity.xml10_content()).ok_or_else(invalid)?
                };
                if let Some(output) = stack.last_mut().and_then(|item| item.text.as_mut()) {
                    append(output, value)?;
                }
            }
            Event::DocType(_) => return Err(invalid()),
            Event::Eof if root && stack.is_empty() => return Ok(entries),
            Event::Eof => return Err(invalid()),
            _ => (),
        }
    }
}
