//! What a **Basalt** model file (`.basalt`) says of its tokenizer and its
//! chat format, read from the file itself (D886).
//!
//! Basalt is an engine grown from Strata's code that speaks the same line
//! protocol. Its model is one file — or parts, `NAME-01.basalt`,
//! `NAME-02.basalt`, … — that carries everything, the tokenizer included,
//! so there is no pack directory to point at. The layout is Basalt's own
//! (`tools/model_file.py`, `include/basalt/core/model_format.hpp`), little
//! endian:
//!
//! | bytes | what |
//! |---|---|
//! | 64 | the header: `BASALTMF`, version `u32`, sections `u32`, file bytes `u64`, this part `u8`, further parts `u8`, 6 unused, the pack's id (32) |
//! | 128 each | the section table: name (64, NUL-padded), offset `u64`, bytes `u64`, sha256 (32), part `u8`, 15 unused |
//!
//! The header and the table fit in the first 64 KiB; a section's offset is
//! inside the file of its own part. Only the sections named here are read —
//! about 25 MB of a file of tens of gigabytes — and each is held to its
//! sha256: a vocabulary with one byte changed can still be a vocabulary, and
//! its prompt fluent tokens that say something else.
//!
//! **The chat format is the pack's word, not a template's.** A Qwen4 pack
//! carries no Jinja template: its metadata says
//! `"tokenizer.chat_protocol": "qwen4"`, and Basalt's server then writes the
//! conversation with Qwen's own encoder. Read here by the same rule — that
//! key, else the `qwen4` pre-tokenizer — and handed to
//! [`Family::of_protocol`](super::chat::Family::of_protocol).

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::tokenizer::{Tokenizer, TokenizerError};

const MAGIC: &[u8; 8] = b"BASALTMF";
/// A pack of one file; [`IN_PARTS`] is a pack of several.
const ONE_FILE: u32 = 2;
const IN_PARTS: u32 = 3;
const HEADER_BYTES: usize = 64 << 10;
const HEAD: usize = 64;
const ENTRY: usize = 128;
/// What the first part of a pack in parts is named by.
const FIRST_SUFFIX: &str = "-01.basalt";
/// The largest section read here. The real ones are a few megabytes; a
/// table that says more is damaged, and nothing is allocated for it.
const SECTION_LIMIT: u64 = 256 << 20;

/// Why a Basalt model file could not be read. A sentence for a log line and
/// for the detail beside the engine's refusal — never translated.
#[derive(Debug, thiserror::Error)]
pub enum ModelFileError {
    #[error("{file}: {why}")]
    Io { file: String, why: std::io::Error },
    #[error("{0} is not a Basalt model file")]
    NotBasalt(String),
    #[error("{file} is a Basalt model file of version {version}, and this build reads {ONE_FILE} and {IN_PARTS}")]
    Version { file: String, version: u32 },
    #[error("{0} is not the first part of its model")]
    NotFirstPart(String),
    #[error("{0} is not a part of this model")]
    NotThisPack(String),
    #[error("the model file has no {0} section")]
    NoSection(&'static str),
    #[error("the {0} section lies outside its file or is too large")]
    BadSection(&'static str),
    #[error("the {0} section's sha256 is not the header's: the model file is damaged")]
    Damaged(&'static str),
    #[error("the {section} section does not read: {why}")]
    Unreadable { section: &'static str, why: String },
    #[error(transparent)]
    Tokenizer(#[from] TokenizerError),
}

/// What a model file says of how its model is spoken to.
#[derive(Debug)]
pub struct Model {
    pub tokenizer: Tokenizer,
    /// The protocol its chat is written in (`qwen4`), when the pack says.
    pub protocol: Option<String>,
    /// Its chat template, when it carries one.
    pub template: Option<String>,
}

/// The two metadata keys read; the rest — the vocabulary again, every
/// tensor — is skipped without being kept.
#[derive(Debug, Default, serde::Deserialize)]
struct Meta {
    #[serde(default)]
    gguf_kv: Facts,
}

#[derive(Debug, Default, serde::Deserialize)]
struct Facts {
    #[serde(default, rename = "tokenizer.chat_protocol")]
    protocol: Option<String>,
    #[serde(default, rename = "tokenizer.ggml.pre")]
    pre: Option<String>,
}

impl Facts {
    /// The protocol by Basalt's own rule: the key that names it, else the
    /// pre-tokenizer only Qwen4 has.
    fn protocol(self) -> Option<String> {
        self.protocol
            .filter(|name| !name.is_empty())
            .or_else(|| self.pre.filter(|pre| pre == "qwen4"))
    }
}

/// Read the tokenizer and the chat format from the model file at `path` —
/// part 1 when it comes in parts.
///
/// # Errors
/// A file that does not read, is not a Basalt model file of a version this
/// build knows, lacks a section or holds a damaged one, or whose tokenizer
/// this build does not have.
pub fn read(path: &Path) -> Result<Model, ModelFileError> {
    let mut pack = Pack::open(path)?;
    let summary = pack.json("tokenizer/tokenizer.json")?;
    let vocab = pack.json("tokenizer/vocab.json")?;
    let types = pack.json("tokenizer/token_type.json")?;
    let merges = pack.text("tokenizer/merges.txt")?;
    let tokenizer = Tokenizer::from_parts(&summary, &vocab, &types, &merges)?;
    let template = match pack.text("tokenizer/chat_template.jinja") {
        Ok(template) => Some(template),
        Err(ModelFileError::NoSection(_)) => None,
        Err(other) => return Err(other),
    };
    let meta: Meta =
        serde_json::from_slice(&pack.bytes("meta")?).map_err(|e| ModelFileError::Unreadable {
            section: "meta",
            why: e.to_string(),
        })?;
    Ok(Model {
        tokenizer,
        protocol: meta.gguf_kv.protocol(),
        template,
    })
}

/// One file's header.
struct Head {
    sections: usize,
    part: u8,
    further: u8,
    pack: [u8; 32],
    /// The header and the section table, as read.
    bytes: Vec<u8>,
}

/// Where one section is.
struct Section {
    name: String,
    part: u8,
    offset: u64,
    bytes: u64,
    sha256: [u8; 32],
}

struct Pack {
    path: PathBuf,
    /// Part 1, held open.
    file: File,
    head: Head,
    sections: Vec<Section>,
}

impl Pack {
    fn open(path: &Path) -> Result<Pack, ModelFileError> {
        let mut file = File::open(path).map_err(|e| io(path, e))?;
        let head = Head::read(&mut file, path)?;
        if head.part != 0 {
            return Err(ModelFileError::NotFirstPart(named(path)));
        }
        let sections = head
            .bytes
            .get(HEAD..)
            .unwrap_or_default()
            .as_chunks::<ENTRY>()
            .0
            .iter()
            .take(head.sections)
            .map(|entry| {
                let name = &entry[..64];
                let end = name.iter().position(|b| *b == 0).unwrap_or(name.len());
                let mut sha256 = [0; 32];
                sha256.copy_from_slice(&entry[80..112]);
                Section {
                    name: String::from_utf8_lossy(&name[..end]).into_owned(),
                    offset: u64_at(entry, 64),
                    bytes: u64_at(entry, 72),
                    part: entry[112],
                    sha256,
                }
            })
            .collect();
        Ok(Pack {
            path: path.to_owned(),
            file,
            head,
            sections,
        })
    }

    fn bytes(&mut self, name: &'static str) -> Result<Vec<u8>, ModelFileError> {
        let section = self
            .sections
            .iter()
            .find(|section| section.name == name)
            .ok_or(ModelFileError::NoSection(name))?;
        let (offset, bytes, sha256) = (section.offset, section.bytes, section.sha256);
        let mut other;
        let (file, path) = if section.part == 0 {
            (&mut self.file, self.path.clone())
        } else {
            let path = part_path(&self.path, section.part)
                .filter(|_| section.part <= self.head.further)
                .ok_or(ModelFileError::BadSection(name))?;
            other = File::open(&path).map_err(|e| io(&path, e))?;
            let head = Head::read(&mut other, &path)?;
            if head.part != section.part || head.pack != self.head.pack {
                return Err(ModelFileError::NotThisPack(named(&path)));
            }
            (&mut other, path)
        };
        let size = file.metadata().map_err(|e| io(&path, e))?.len();
        let inside = offset.checked_add(bytes).is_some_and(|end| end <= size);
        let length = usize::try_from(bytes)
            .ok()
            .filter(|_| inside && bytes <= SECTION_LIMIT)
            .ok_or(ModelFileError::BadSection(name))?;
        let mut read = vec![0; length];
        file.seek(SeekFrom::Start(offset))
            .and_then(|_| file.read_exact(&mut read))
            .map_err(|e| io(&path, e))?;
        if Sha256::digest(&read)[..] != sha256 {
            return Err(ModelFileError::Damaged(name));
        }
        Ok(read)
    }

    fn text(&mut self, name: &'static str) -> Result<String, ModelFileError> {
        String::from_utf8(self.bytes(name)?).map_err(|e| ModelFileError::Unreadable {
            section: name,
            why: e.to_string(),
        })
    }

    fn json(&mut self, name: &'static str) -> Result<serde_json::Value, ModelFileError> {
        serde_json::from_slice(&self.bytes(name)?).map_err(|e| ModelFileError::Unreadable {
            section: name,
            why: e.to_string(),
        })
    }
}

impl Head {
    fn read(file: &mut File, path: &Path) -> Result<Head, ModelFileError> {
        let mut bytes = Vec::with_capacity(HEADER_BYTES);
        file.take(HEADER_BYTES as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| io(path, e))?;
        if bytes.len() < HEADER_BYTES || !bytes.starts_with(MAGIC) {
            return Err(ModelFileError::NotBasalt(named(path)));
        }
        let version = u32_at(&bytes, 8);
        let (part, further) = (bytes[24], bytes[25]);
        if !matches!(version, ONE_FILE | IN_PARTS) {
            return Err(ModelFileError::Version {
                file: named(path),
                version,
            });
        }
        let mut pack = [0; 32];
        pack.copy_from_slice(&bytes[32..HEAD]);
        Ok(Head {
            sections: u32_at(&bytes, 12) as usize,
            part,
            // Version 2 has no parts, whatever the byte says.
            further: if version == IN_PARTS { further } else { 0 },
            pack,
            bytes,
        })
    }
}

/// The file of part `part` (from 0) of the pack whose first part is
/// `first`: its trailing `-01` becomes `-02`, `-03`, …
fn part_path(first: &Path, part: u8) -> Option<PathBuf> {
    let name = first.file_name()?.to_str()?;
    let stem = name.strip_suffix(FIRST_SUFFIX)?;
    Some(first.with_file_name(format!("{stem}-{:02}.basalt", u32::from(part) + 1)))
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    let mut four = [0; 4];
    four.copy_from_slice(&bytes[at..at + 4]);
    u32::from_le_bytes(four)
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    let mut eight = [0; 8];
    eight.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(eight)
}

fn named(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn io(path: &Path, why: std::io::Error) -> ModelFileError {
    ModelFileError::Io {
        file: named(path),
        why,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::{Path, PathBuf};

    use serde_json::json;
    use sha2::{Digest, Sha256};

    use super::{
        part_path, read, File, ModelFileError, ENTRY, HEAD, HEADER_BYTES, MAGIC, SECTION_LIMIT,
    };
    use crate::strata::tokenizer::tests::tiny_parts;

    /// A directory of its own, gone with the test.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Scratch {
            let dir =
                std::env::temp_dir().join(format!("wipemark-basalt-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("scratch");
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// One part's bytes: its header, the table of `listed` (name, part,
    /// offset, bytes) and `body` after the first 64 KiB. A section that is in
    /// `body` has its sha256; one of another part, that is there at the same
    /// place, is given it by [`digest`].
    fn part(
        version: u32,
        (index, further): (u8, u8),
        pack: u8,
        listed: &[(&str, u8, u64, u64)],
        body: &[u8],
    ) -> Vec<u8> {
        let mut file = vec![0; HEADER_BYTES];
        file[..8].copy_from_slice(MAGIC);
        file[8..12].copy_from_slice(&version.to_le_bytes());
        file[12..16].copy_from_slice(&u32::try_from(listed.len()).unwrap().to_le_bytes());
        file[24] = index;
        file[25] = further;
        file[32..HEAD].fill(pack);
        for (n, (name, part, offset, bytes)) in listed.iter().enumerate() {
            let entry = &mut file[HEAD + n * ENTRY..][..ENTRY];
            entry[..name.len()].copy_from_slice(name.as_bytes());
            entry[64..72].copy_from_slice(&offset.to_le_bytes());
            entry[72..80].copy_from_slice(&bytes.to_le_bytes());
            entry[112] = *part;
            let inside = offset
                .checked_sub(HEADER_BYTES as u64)
                .and_then(|from| Some(from as usize..from.checked_add(*bytes)? as usize))
                .and_then(|range| body.get(range));
            if let Some(section) = inside {
                entry[80..112].copy_from_slice(&Sha256::digest(section));
            }
        }
        file.extend_from_slice(body);
        file
    }

    /// Gives the section `n` of the table in `file` the sha256 of `bytes`.
    fn digest(file: &mut [u8], n: usize, bytes: &[u8]) {
        file[HEAD + n * ENTRY + 80..][..32].copy_from_slice(&Sha256::digest(bytes));
    }

    /// The sections of a small Qwen4 model, with `meta` as its metadata.
    fn sections(meta: &serde_json::Value) -> Vec<(&'static str, Vec<u8>)> {
        let (summary, vocab, types, merges) = tiny_parts("qwen4");
        vec![
            ("tokenizer/merges.txt", merges.into_bytes()),
            ("tokenizer/token_type.json", types.to_string().into_bytes()),
            ("tokenizer/tokenizer.json", summary.to_string().into_bytes()),
            ("tokenizer/vocab.json", vocab.to_string().into_bytes()),
            ("meta", meta.to_string().into_bytes()),
        ]
    }

    /// A one-file model of `sections`, written to `path`.
    fn write(path: &Path, sections: &[(&'static str, Vec<u8>)]) {
        let mut listed = Vec::new();
        let mut body = Vec::new();
        for (name, bytes) in sections {
            let offset = (HEADER_BYTES + body.len()) as u64;
            listed.push((*name, 0, offset, bytes.len() as u64));
            body.extend_from_slice(bytes);
        }
        std::fs::write(path, part(2, (0, 0), 0, &listed, &body)).expect("written");
    }

    fn qwen4() -> serde_json::Value {
        json!({ "name": "Tiny", "tensors": { "a": [1, 2] },
                "gguf_kv": { "tokenizer.ggml.tokens": ["a"], "tokenizer.chat_protocol": "qwen4" } })
    }

    #[test]
    fn the_tokenizer_and_the_protocol_come_out_of_the_model_file() {
        let dir = Scratch::new("one");
        let path = dir.0.join("tiny.basalt");
        write(&path, &sections(&qwen4()));
        let model = read(&path).expect("a model");
        assert_eq!(model.protocol.as_deref(), Some("qwen4"));
        assert_eq!(model.template, None);
        let ids = model.tokenizer.encode("Hello world");
        assert_eq!(ids.len(), 2, "its merges and its vocabulary are read");
        assert_eq!(model.tokenizer.decode(&ids), "Hello world");
        assert!(model.tokenizer.special("<|im_end|>").is_some());

        // A template of its own is read too.
        let mut with = sections(&json!({}));
        with.push(("tokenizer/chat_template.jinja", b"{{ x }}".to_vec()));
        write(&path, &with);
        let model = read(&path).expect("a model");
        assert_eq!(model.template.as_deref(), Some("{{ x }}"));
        assert_eq!(model.protocol, None);
    }

    /// Basalt's own rule: the key, else the pre-tokenizer only Qwen4 has.
    #[test]
    fn a_pack_that_names_no_protocol_is_told_by_its_pre_tokenizer() {
        let dir = Scratch::new("pre");
        let path = dir.0.join("tiny.basalt");
        for (facts, protocol) in [
            (json!({ "tokenizer.ggml.pre": "qwen4" }), Some("qwen4")),
            (json!({ "tokenizer.ggml.pre": "qwen35" }), None),
            (
                json!({ "tokenizer.ggml.pre": "qwen4", "tokenizer.chat_protocol": "other" }),
                Some("other"),
            ),
            (
                json!({ "tokenizer.ggml.pre": "qwen4", "tokenizer.chat_protocol": "" }),
                Some("qwen4"),
            ),
        ] {
            write(&path, &sections(&json!({ "gguf_kv": facts })));
            let model = read(&path).expect("a model");
            assert_eq!(model.protocol.as_deref(), protocol, "{facts}");
        }
    }

    #[test]
    fn a_section_of_a_later_part_is_read_from_that_parts_file() {
        let dir = Scratch::new("parts");
        let first = dir.0.join("tiny-01.basalt");
        let second = dir.0.join("tiny-02.basalt");
        let at = HEADER_BYTES as u64;
        // The metadata in part 2, everything else in part 1.
        let mut listed = Vec::new();
        let mut body = Vec::new();
        let mut later = Vec::new();
        for (name, bytes) in sections(&qwen4()) {
            let size = bytes.len() as u64;
            if name == "meta" {
                listed.push((name, 1, at, size));
                later = bytes;
            } else {
                listed.push((name, 0, at + body.len() as u64, size));
                body.extend_from_slice(&bytes);
            }
        }
        let mut file = part(3, (0, 1), 7, &listed, &body);
        let meta = listed.iter().position(|(name, ..)| *name == "meta");
        digest(&mut file, meta.expect("listed"), &later);
        std::fs::write(&first, file).expect("part 1");
        let write_second = |index, pack| {
            let listed = [("meta", index, at, later.len() as u64)];
            std::fs::write(&second, part(3, (index, 1), pack, &listed, &later)).expect("part 2");
        };

        write_second(1, 7);
        let model = read(&first).expect("a model in parts");
        assert_eq!(model.protocol.as_deref(), Some("qwen4"));

        // Another pack's part 2, and no part 2 at all.
        write_second(1, 8);
        assert!(matches!(read(&first), Err(ModelFileError::NotThisPack(_))));
        std::fs::remove_file(&second).expect("removed");
        assert!(matches!(read(&first), Err(ModelFileError::Io { .. })));

        // A later part is not where a model starts.
        write_second(1, 7);
        assert!(matches!(
            read(&second),
            Err(ModelFileError::NotFirstPart(_))
        ));
        assert_eq!(part_path(Path::new("/m/one.basalt"), 1), None);
    }

    /// One byte of a section, and what it says still reads: the type of
    /// `<|im_end|>` made an ordinary token's, a token spelled otherwise.
    #[test]
    fn a_section_that_is_not_its_sha256_is_refused_by_name() {
        let dir = Scratch::new("damaged");
        let path = dir.0.join("tiny.basalt");
        write(&path, &sections(&qwen4()));
        let whole = std::fs::read(&path).expect("written");
        let find = |needle: &[u8]| {
            let at = whole.windows(needle.len()).position(|w| w == needle);
            at.expect("in the file")
        };
        for (section, at, byte) in [
            ("tokenizer/token_type.json", find(b"1,3,3,3,4,4]") + 6, b'1'),
            ("tokenizer/vocab.json", find(b"\"xyz\"") + 1, b'w'),
            ("tokenizer/merges.txt", find(b"aa a\n") + 4, b' '),
            ("meta", find(b"Tiny"), b'L'),
        ] {
            let mut file = whole.clone();
            assert_ne!(file[at], byte, "{section}");
            file[at] = byte;
            std::fs::write(&path, &file).expect("written");
            let refused = read(&path).expect_err(section);
            assert!(
                matches!(refused, ModelFileError::Damaged(name) if name == section),
                "{section}: {refused}"
            );
        }
        std::fs::write(&path, &whole).expect("written");
        read(&path).expect("the whole file still reads");
    }

    #[test]
    fn a_file_that_is_no_model_of_this_kind_is_refused_by_name() {
        let dir = Scratch::new("refused");
        let path = dir.0.join("x.basalt");
        let refused = |bytes: &[u8]| {
            std::fs::write(&path, bytes).expect("written");
            read(&path).expect_err("refused").to_string()
        };
        assert_eq!(refused(b"GGUF"), "x.basalt is not a Basalt model file");
        assert_eq!(
            refused(&vec![0; HEADER_BYTES]),
            "x.basalt is not a Basalt model file"
        );
        assert!(refused(&part(1, (0, 0), 0, &[], &[])).contains("version 1"));
        assert!(refused(&part(2, (0, 0), 0, &[], &[])).contains("no tokenizer/tokenizer.json"));

        // A table that points outside the file, or claims more than any
        // tokenizer has: refused before anything is allocated for it.
        for (offset, bytes) in [
            (HEADER_BYTES as u64, 3),
            (u64::MAX, 2),
            (0, u64::MAX),
            (HEADER_BYTES as u64 + 2, 1),
        ] {
            let listed = [("tokenizer/tokenizer.json", 0, offset, bytes)];
            let why = refused(&part(2, (0, 0), 0, &listed, b"{}"));
            assert!(why.contains("outside its file"), "{offset} {bytes}: {why}");
        }
        // Inside its file and still too large; the file is a hole.
        let at = HEADER_BYTES as u64;
        let listed = [("tokenizer/tokenizer.json", 0, at, SECTION_LIMIT + 1)];
        std::fs::write(&path, part(2, (0, 0), 0, &listed, &[])).expect("written");
        File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_len(at + SECTION_LIMIT + 1))
            .expect("grown");
        let why = read(&path).expect_err("refused").to_string();
        assert!(why.contains("too large"), "{why}");

        let listed = [("tokenizer/tokenizer.json", 0, HEADER_BYTES as u64, 1)];
        let why = refused(&part(2, (0, 0), 0, &listed, b"{}"));
        assert!(
            why.contains("tokenizer.json section does not read"),
            "{why}"
        );
    }
}
