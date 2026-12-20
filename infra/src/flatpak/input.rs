//! Bounded reads for deployed AppStream files.
use super::*;
use std::io::{BufRead, BufReader};

pub(super) const COMPRESSED_LIMIT: usize = 64 * 1024 * 1024;
pub(super) const XML_LIMIT: usize = 128 * 1024 * 1024;
const BUFFER: usize = 32 * 1024;

struct Limited<'a, 'w, R> {
    input: R,
    limit: usize,
    bytes: &'a mut usize,
    reason: &'static str,
    work: &'a Work<'w>,
}

impl<R: Read> Read for Limited<'_, '_, R> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        self.work
            .poll()
            .map_err(|_| io::Error::other("AppStream interrupted"))?;
        let size = output.len().min(self.limit - *self.bytes + 1);
        let count = self.input.read(&mut output[..size])?;
        if count > self.limit - *self.bytes {
            tracing::debug!(
                reason = self.reason,
                limit = self.limit,
                "AppStream rejected"
            );
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "AppStream size limit",
            ));
        }
        *self.bytes += count;
        Ok(count)
    }
}

struct Gzip<R> {
    input: R,
    decoder: gio::ZlibDecompressor,
    finished: bool,
}

impl<R: BufRead> Read for Gzip<R> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        if self.finished || output.is_empty() {
            return Ok(0);
        }
        loop {
            let input = self.input.fill_buf()?;
            let flags = if input.is_empty() {
                gio::ConverterFlags::INPUT_AT_END
            } else {
                gio::ConverterFlags::NONE
            };
            let (state, read, written) = self
                .decoder
                .convert(input, &mut *output, flags)
                .map_err(|_| gzip_error("gzip_integrity"))?;
            self.input.consume(read);
            if state == gio::ConverterResult::Finished {
                if !self.input.fill_buf()?.is_empty() {
                    return Err(gzip_error("gzip_trailing_data"));
                }
                self.finished = true;
                return Ok(written);
            }
            if written != 0 {
                return Ok(written);
            }
            if read == 0 {
                return Err(gzip_error("gzip_incomplete"));
            }
        }
    }
}

fn gzip_error(reason: &'static str) -> io::Error {
    tracing::debug!(reason, "AppStream gzip rejected");
    io::Error::new(io::ErrorKind::InvalidData, "invalid AppStream gzip")
}

pub(super) fn parse(
    file: File,
    compressed: bool,
    arch: &str,
    work: &Work,
) -> Result<Vec<xml::Entry>> {
    let started = Instant::now();
    let mut source_bytes = 0;
    let mut decoded_bytes = 0;
    let result = if compressed {
        let input = BufReader::with_capacity(
            BUFFER,
            Limited {
                input: file,
                limit: COMPRESSED_LIMIT,
                bytes: &mut source_bytes,
                reason: "compressed_size",
                work,
            },
        );
        let gzip = Gzip {
            input,
            decoder: gio::ZlibDecompressor::new(gio::ZlibCompressorFormat::Gzip),
            finished: false,
        };
        xml::parse(
            BufReader::with_capacity(
                BUFFER,
                Limited {
                    input: gzip,
                    limit: XML_LIMIT,
                    bytes: &mut decoded_bytes,
                    reason: "decoded_size",
                    work,
                },
            ),
            arch,
            work,
        )
    } else {
        let result = xml::parse(
            BufReader::with_capacity(
                BUFFER,
                Limited {
                    input: file,
                    limit: XML_LIMIT,
                    bytes: &mut decoded_bytes,
                    reason: "decoded_size",
                    work,
                },
            ),
            arch,
            work,
        );
        source_bytes = decoded_bytes;
        result
    };
    tracing::debug!(
        compressed, source_bytes, decoded_bytes, elapsed_ms = %started.elapsed().as_millis(),
        entries = result.as_ref().ok().map(Vec::len),
        failure = ?result.as_ref().err().map(|failure| &failure.kind),
        "AppStream parse complete"
    );
    result
}
