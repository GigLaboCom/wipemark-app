//! The tokenizer a Strata pack ships beside its model (`tokenizer/`): a
//! GPT-2 byte-level BPE read from the GGUF's own metadata — `vocab.json`
//! (token → id), `merges.txt` (one pair per line, by rank), `token_type.json`
//! (GGUF token types, one per id) and a small `tokenizer.json` that names the
//! pre-tokenizer (`"pre"`). Not a Hugging Face `tokenizer.json`: the file of
//! that name in a pack is Strata's own summary of the GGUF fields.
//!
//! Written here rather than taken from a crate (D876): the pack's format is
//! the GGUF's vocabulary, which neither the `tokenizers` crate reads as it
//! stands nor llama.cpp's tokenizer can reach without the native build and a
//! GGUF whose architecture the pinned llama.cpp knows. Byte-level BPE is
//! small, and its one hard part — the pre-tokenizer — is a regular
//! expression the `regex` crate already in the lock runs, but for one
//! look-ahead, which [`Tokenizer::pieces`] spells out.
//!
//! Only the pre-tokenizers this build has checked against Strata's own
//! tokenizer are accepted: `qwen35` and `qwen4` (the same split, `qwen4`
//! with `ignore_merges`). Any other is refused by name — another model's
//! rule splits text differently, and a prompt split by the wrong one still
//! reads as fluent tokens.
//!
//! Message text is encoded as **text**, always: a control token's spelling
//! inside a document (`<|im_end|>`, `<think>`) is never the control token.
//! The chat template's own markers are looked up by name
//! ([`Tokenizer::special`]) and placed between the text pieces by the
//! caller.

use std::collections::{BinaryHeap, HashMap};
use std::path::Path;

use regex::Regex;

/// GGUF token type of a control token (`<|im_start|>`, `<|im_end|>`,
/// `<|endoftext|>`): never written as text.
const CONTROL: u8 = 3;
/// GGUF token type of a user-defined token (`<think>`, `<tool_call>`): its
/// literal spelling, as text.
const USER_DEFINED: u8 = 4;

/// The `qwen35` pre-tokenizer as llama.cpp spells it
/// (`LLAMA_VOCAB_PRE_TYPE_QWEN35`), less its `\s+(?!\S)` arm: the `regex`
/// crate has no look-ahead, so the last arm is a plain `\s+`, captured, and
/// [`Tokenizer::pieces`] gives back the run's last character when a
/// non-space follows it — what the look-ahead does.
const QWEN35_SPLIT: &str = concat!(
    r"(?:'[sS]|'[tT]|'[rR][eE]|'[vV][eE]|'[mM]|'[lL][lL]|'[dD])",
    r"|[^\r\n\p{L}\p{N}]?[\p{L}\p{M}]+",
    r"|\p{N}",
    r"| ?[^\s\p{L}\p{M}\p{N}]+[\r\n]*",
    r"|\s*[\r\n]+",
    r"|(\s+)",
);

/// Why a pack's tokenizer could not be read. A sentence for a log line and
/// for the detail beside the engine's refusal — never translated.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TokenizerError {
    #[error("{file}: {why}")]
    Unreadable { file: String, why: String },
    #[error("the pre-tokenizer {0:?} is not one this build splits text by")]
    UnknownPreTokenizer(String),
    #[error("the tokenizer names a text normalizer this build does not have ({0:?})")]
    Normalizer(String),
    #[error("merge {line} is not a pair of tokens in the vocabulary")]
    BadMerge { line: usize },
    #[error("merge {line} repeats an earlier pair")]
    RepeatedMerge { line: usize },
    #[error("the vocabulary has no token for byte {0:#04x}")]
    MissingByte(u8),
}

/// A pack's tokenizer, read once.
#[derive(Debug)]
pub struct Tokenizer {
    /// Token by id.
    tokens: Vec<String>,
    /// Id by token.
    ids: HashMap<String, u32>,
    /// GGUF token type by id; missing is a normal token.
    types: Vec<u8>,
    /// Merge rank and the merged token, by the pair it merges.
    merges: HashMap<(u32, u32), (u32, u32)>,
    /// The token of each byte, through the GPT-2 byte alphabet.
    byte_ids: [u32; 256],
    /// Byte by character of the GPT-2 alphabet.
    unicode_to_byte: HashMap<char, u8>,
    /// A piece whose whole spelling is a token is that token (`qwen4`).
    ignore_merges: bool,
    split: Regex,
}

impl Tokenizer {
    /// Read the tokenizer in `dir` — a pack's `tokenizer/`.
    ///
    /// # Errors
    /// A file that is not there or does not parse, a pre-tokenizer or a
    /// normalizer this build does not have, ids that are not each of `0..`
    /// the vocabulary's length once, a type list of another length, a merge
    /// that names a token the vocabulary does not hold or repeats a pair, a
    /// byte with no token.
    pub fn load(dir: &Path) -> Result<Tokenizer, TokenizerError> {
        let read = |name: &str| {
            std::fs::read_to_string(dir.join(name)).map_err(|e| TokenizerError::Unreadable {
                file: name.to_owned(),
                why: e.to_string(),
            })
        };
        let json = |name: &str, text: &str| {
            serde_json::from_str::<serde_json::Value>(text).map_err(|e| {
                TokenizerError::Unreadable {
                    file: name.to_owned(),
                    why: e.to_string(),
                }
            })
        };
        let summary = json("tokenizer.json", &read("tokenizer.json")?)?;
        let vocab = json("vocab.json", &read("vocab.json")?)?;
        let types = json("token_type.json", &read("token_type.json")?)?;
        let merges = read("merges.txt")?;
        Self::from_parts(&summary, &vocab, &types, &merges)
    }

    /// The tokenizer from the four files' contents.
    ///
    /// # Errors
    /// As [`Tokenizer::load`].
    pub fn from_parts(
        summary: &serde_json::Value,
        vocab: &serde_json::Value,
        types: &serde_json::Value,
        merges: &str,
    ) -> Result<Tokenizer, TokenizerError> {
        let unreadable = |file: &str, why: &str| TokenizerError::Unreadable {
            file: file.to_owned(),
            why: why.to_owned(),
        };
        // An absent `pre` is the qwen35 rule, as Strata reads one.
        let pre = summary
            .get("pre")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("qwen35");
        if !matches!(pre, "qwen35" | "qwen4") {
            return Err(TokenizerError::UnknownPreTokenizer(pre.to_owned()));
        }
        if let Some(normalizer) = summary
            .get("normalizer")
            .and_then(serde_json::Value::as_str)
            .filter(|n| !n.is_empty())
        {
            return Err(TokenizerError::Normalizer(normalizer.to_owned()));
        }
        let ignore_merges = pre == "qwen4"
            || summary
                .get("ignore_merges")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);

        let vocab = vocab
            .as_object()
            .ok_or_else(|| unreadable("vocab.json", "not an object"))?;
        let mut tokens = vec![String::new(); vocab.len()];
        let mut taken = vec![false; vocab.len()];
        let mut ids = HashMap::with_capacity(vocab.len());
        for (token, id) in vocab {
            let id = id
                .as_u64()
                .and_then(|id| u32::try_from(id).ok())
                .filter(|id| (*id as usize) < tokens.len())
                .ok_or_else(|| unreadable("vocab.json", "an id outside the vocabulary"))?;
            if std::mem::replace(&mut taken[id as usize], true) {
                return Err(unreadable(
                    "vocab.json",
                    &format!("two tokens share the id {id}"),
                ));
            }
            tokens[id as usize].clone_from(token);
            ids.insert(token.clone(), id);
        }
        let types: Vec<u8> = types
            .as_array()
            .ok_or_else(|| unreadable("token_type.json", "not a list"))?
            .iter()
            .map(|t| t.as_u64().and_then(|t| u8::try_from(t).ok()))
            .collect::<Option<_>>()
            .ok_or_else(|| unreadable("token_type.json", "a type that is not a small number"))?;
        // A short list would leave the last tokens, `<|im_end|>` among them,
        // ordinary text.
        if types.len() != tokens.len() {
            let why = format!("{} types for {} tokens", types.len(), tokens.len());
            return Err(unreadable("token_type.json", &why));
        }

        let mut ranked = HashMap::new();
        for (line, merge) in merges.lines().enumerate() {
            if merge.is_empty() || merge.starts_with("#version") {
                continue;
            }
            let pair = merge.split_once(' ').and_then(|(left, right)| {
                let merged = format!("{left}{right}");
                Some((
                    *ids.get(left)?,
                    *ids.get(right)?,
                    *ids.get(merged.as_str())?,
                ))
            });
            let Some((left, right, merged)) = pair else {
                return Err(TokenizerError::BadMerge { line: line + 1 });
            };
            let rank = u32::try_from(ranked.len()).unwrap_or(u32::MAX);
            // Which of two ranks counts is not said anywhere: Strata's and
            // Basalt's own readers keep the last, others the first.
            if ranked.insert((left, right), (rank, merged)).is_some() {
                return Err(TokenizerError::RepeatedMerge { line: line + 1 });
            }
        }

        let alphabet = byte_alphabet();
        let mut byte_ids = [0u32; 256];
        let mut unicode_to_byte = HashMap::with_capacity(256);
        for (byte, ch) in alphabet.iter().enumerate() {
            let byte = byte as u8;
            byte_ids[byte as usize] = *ids
                .get(ch.to_string().as_str())
                .ok_or(TokenizerError::MissingByte(byte))?;
            unicode_to_byte.insert(*ch, byte);
        }
        let split =
            Regex::new(QWEN35_SPLIT).map_err(|e| unreadable("pre-tokenizer", &e.to_string()))?;
        Ok(Tokenizer {
            tokens,
            ids,
            types,
            merges: ranked,
            byte_ids,
            unicode_to_byte,
            ignore_merges,
            split,
        })
    }

    /// How many tokens the vocabulary holds.
    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    /// Whether the vocabulary is empty — never, once loaded.
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// The id of a control or user-defined token by its spelling
    /// (`<|im_start|>`, `<think>`), or `None` when the vocabulary has none —
    /// never an ordinary token that happens to be spelled so.
    pub fn special(&self, literal: &str) -> Option<u32> {
        let id = *self.ids.get(literal)?;
        matches!(self.type_of(id), CONTROL | USER_DEFINED).then_some(id)
    }

    /// Whether `id` is a control token: it ends a turn or opens one, and is
    /// never part of an answer's text.
    pub fn is_control(&self, id: u32) -> bool {
        self.type_of(id) == CONTROL
    }

    fn type_of(&self, id: u32) -> u8 {
        self.types.get(id as usize).copied().unwrap_or(1)
    }

    /// `text` as tokens, every character of it text — no control or
    /// user-defined token is matched in it.
    pub fn encode(&self, text: &str) -> Vec<u32> {
        let mut out = Vec::with_capacity(text.len() / 3 + 1);
        for piece in self.pieces(text) {
            self.encode_piece(piece, &mut out);
        }
        out
    }

    /// The pre-tokenizer's pieces of `text`, in order, covering all of it.
    pub fn pieces<'t>(&self, text: &'t str) -> Vec<&'t str> {
        let mut pieces = Vec::new();
        let mut at = 0;
        while at < text.len() {
            let Some(found) = self.split.captures_at(text, at) else {
                pieces.push(&text[at..]);
                break;
            };
            let whole = found.get(0).map_or(at..text.len(), |m| m.range());
            if whole.start > at {
                // Nothing in the rule leaves a character unmatched; were it
                // to, the character is kept rather than dropped.
                pieces.push(&text[at..whole.start]);
            }
            let mut end = whole.end;
            // `\s+(?!\S)`: a run of white space followed by something else
            // gives its last character to what follows, unless it is that
            // one character alone (then `\s+` takes it).
            if found.get(1).is_some() {
                let run = &text[whole.start..whole.end];
                let followed = text[whole.end..]
                    .chars()
                    .next()
                    .is_some_and(|next| !next.is_whitespace());
                if followed && run.chars().count() > 1 {
                    let last = run.chars().next_back().map_or(0, char::len_utf8);
                    end -= last;
                }
            }
            if end == whole.start {
                // An empty match cannot happen with these arms; guard the
                // loop all the same.
                end = text[whole.start..]
                    .chars()
                    .next()
                    .map_or(text.len(), |c| whole.start + c.len_utf8());
            }
            pieces.push(&text[whole.start..end]);
            at = end;
        }
        pieces
    }

    fn encode_piece(&self, piece: &str, out: &mut Vec<u32>) {
        if self.ignore_merges {
            let spelled: String = piece.bytes().map(|b| byte_alphabet()[b as usize]).collect();
            if let Some(id) = self.ids.get(&spelled) {
                out.push(*id);
                return;
            }
        }
        let symbols: Vec<u32> = piece.bytes().map(|b| self.byte_ids[b as usize]).collect();
        out.extend(self.merge(symbols));
    }

    /// Byte-pair merges over `symbols`, the lowest rank first and of equal
    /// ranks the leftmost — the order BPE was trained in, not the order the
    /// pairs stand. A heap over the pairs and a linked list over the
    /// symbols, so a long piece (a CJK run, a minified line) is not
    /// rescanned after every merge.
    fn merge(&self, mut symbols: Vec<u32>) -> Vec<u32> {
        let n = symbols.len();
        if n < 2 {
            return symbols;
        }
        let mut next: Vec<usize> = (1..=n).collect();
        let mut prev: Vec<usize> = (0..n).map(|i| i.wrapping_sub(1)).collect();
        let mut alive = vec![true; n];
        let mut heap = BinaryHeap::new();
        let push = |heap: &mut BinaryHeap<_>, symbols: &[u32], left: usize, right: usize| {
            if let Some((rank, _)) = self.merges.get(&(symbols[left], symbols[right])) {
                heap.push(std::cmp::Reverse((
                    *rank,
                    left,
                    symbols[left],
                    symbols[right],
                )));
            }
        };
        for i in 0..n - 1 {
            push(&mut heap, &symbols, i, i + 1);
        }
        while let Some(std::cmp::Reverse((_, left, a, b))) = heap.pop() {
            let right = next[left];
            // Stale: one of its two symbols has merged since it was pushed.
            if !alive[left] || right >= n || symbols[left] != a || symbols[right] != b {
                continue;
            }
            let Some((_, merged)) = self.merges.get(&(a, b)) else {
                continue;
            };
            symbols[left] = *merged;
            alive[right] = false;
            next[left] = next[right];
            if next[left] < n {
                prev[next[left]] = left;
                push(&mut heap, &symbols, left, next[left]);
            }
            let before = prev[left];
            if before < n {
                push(&mut heap, &symbols, before, left);
            }
        }
        symbols
            .into_iter()
            .zip(alive)
            .filter_map(|(symbol, alive)| alive.then_some(symbol))
            .collect()
    }

    /// The bytes one token stands for: a control token none, a user-defined
    /// one its spelling, any other its characters through the byte alphabet.
    /// `None` for an id outside the vocabulary.
    pub fn token_bytes(&self, id: u32) -> Option<Vec<u8>> {
        let token = self.tokens.get(id as usize)?;
        match self.type_of(id) {
            CONTROL => Some(Vec::new()),
            USER_DEFINED => Some(token.as_bytes().to_vec()),
            _ => Some(
                token
                    .chars()
                    .map(|c| self.unicode_to_byte.get(&c).copied())
                    .collect::<Option<Vec<u8>>>()
                    // A character outside the alphabet in a normal token:
                    // its spelling, rather than nothing.
                    .unwrap_or_else(|| token.as_bytes().to_vec()),
            ),
        }
    }

    /// `ids` as text, control tokens left out — what [`Detokenizer`] gives,
    /// all at once.
    pub fn decode(&self, ids: &[u32]) -> String {
        let mut detok = Detokenizer::default();
        let mut text = String::new();
        for id in ids {
            text.push_str(&detok.push(self, *id));
        }
        text.push_str(&detok.finish());
        text
    }
}

/// The GPT-2 byte alphabet: each byte as a printable character, reversibly
/// — 33..=126, 161..=172 and 174..=255 as themselves, the other 68 shifted
/// past 255 in byte order.
fn byte_alphabet() -> &'static [char; 256] {
    static ALPHABET: std::sync::OnceLock<[char; 256]> = std::sync::OnceLock::new();
    ALPHABET.get_or_init(|| {
        let mut alphabet = ['\0'; 256];
        let mut shifted = 0u32;
        for byte in 0..=255u8 {
            let printable = matches!(byte, 0x21..=0x7e | 0xa1..=0xac | 0xae..=0xff);
            alphabet[byte as usize] = if printable {
                char::from(byte)
            } else {
                shifted += 1;
                char::from_u32(255 + shifted).unwrap_or('\u{fffd}')
            };
        }
        alphabet
    })
}

/// Tokens back to text as they arrive: a character split across two tokens
/// is held until its last byte comes, and a byte sequence that can never be
/// UTF-8 is U+FFFD.
#[derive(Debug, Default)]
pub struct Detokenizer {
    pending: Vec<u8>,
}

impl Detokenizer {
    /// The text `id` completes — possibly nothing yet.
    pub fn push(&mut self, tokenizer: &Tokenizer, id: u32) -> String {
        if let Some(bytes) = tokenizer.token_bytes(id) {
            self.pending.extend_from_slice(&bytes);
        }
        self.take(false)
    }

    /// Whatever is held, at the end of an answer.
    pub fn finish(&mut self) -> String {
        self.take(true)
    }

    fn take(&mut self, all: bool) -> String {
        let mut text = String::new();
        loop {
            match std::str::from_utf8(&self.pending) {
                Ok(valid) => {
                    text.push_str(valid);
                    self.pending.clear();
                    return text;
                }
                Err(e) => {
                    let good = e.valid_up_to();
                    text.push_str(std::str::from_utf8(&self.pending[..good]).unwrap_or_default());
                    match e.error_len() {
                        // Bytes that can never start a character here.
                        Some(bad) => {
                            text.push('\u{fffd}');
                            self.pending.drain(..good + bad);
                        }
                        // A character not finished yet.
                        None if all => {
                            text.push('\u{fffd}');
                            self.pending.clear();
                            return text;
                        }
                        None => {
                            self.pending.drain(..good);
                            return text;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::{byte_alphabet, Detokenizer, Tokenizer, TokenizerError};

    /// A small vocabulary with the full byte alphabet, a few merges and
    /// Qwen's specials — the shape of a pack's, in a few hundred tokens.
    pub(crate) fn tiny() -> Tokenizer {
        let (summary, vocab, types, merges) = tiny_parts("qwen35");
        Tokenizer::from_parts(&summary, &vocab, &types, &merges).expect("the tiny tokenizer")
    }

    /// The four files of [`tiny`], for a test that writes them to disk.
    pub(crate) fn tiny_parts(
        pre: &str,
    ) -> (
        serde_json::Value,
        serde_json::Value,
        serde_json::Value,
        String,
    ) {
        let mut tokens: Vec<String> = byte_alphabet().iter().map(char::to_string).collect();
        let mut types = vec![1u8; tokens.len()];
        let merges = [
            ("Ġ", "w"),
            ("o", "r"),
            ("Ġw", "or"),
            ("l", "d"),
            ("Ġwor", "ld"),
            ("H", "e"),
            ("l", "l"),
            ("He", "ll"),
            ("Hell", "o"),
            ("a", "a"),
            ("aa", "a"),
        ];
        for (left, right) in merges {
            let merged = format!("{left}{right}");
            if !tokens.contains(&merged) {
                tokens.push(merged);
                types.push(1);
            }
        }
        // A token no merge makes: only `ignore_merges` reaches it.
        tokens.push("xyz".to_owned());
        types.push(1);
        for (special, kind) in [
            ("<|endoftext|>", 3u8),
            ("<|im_start|>", 3),
            ("<|im_end|>", 3),
            ("<think>", 4),
            ("</think>", 4),
        ] {
            tokens.push(special.to_owned());
            types.push(kind);
        }
        let vocab: serde_json::Map<String, serde_json::Value> = tokens
            .iter()
            .enumerate()
            .map(|(id, token)| (token.clone(), json!(id)))
            .collect();
        let merges: String = merges
            .iter()
            .map(|(left, right)| format!("{left} {right}\n"))
            .collect();
        (
            json!({ "model": "gpt2", "pre": pre }),
            serde_json::Value::Object(vocab),
            json!(types),
            merges,
        )
    }

    #[test]
    fn every_string_comes_back_byte_for_byte() {
        let tokenizer = tiny();
        for text in [
            "Hello world",
            "Hello,  world!\n\n  Indented\tline.   ",
            "Привет, мир — „Grüße“ 你好 👍🏽 e\u{301}",
            "\u{0}\u{1}\u{7f} control bytes",
            "Keep ⟦1⟧ in place.\r\n",
            "",
        ] {
            assert_eq!(tokenizer.decode(&tokenizer.encode(text)), text, "{text:?}");
        }
    }

    #[test]
    fn merges_go_by_rank_not_by_position() {
        let tokenizer = tiny();
        let id = |t: &str| tokenizer.ids[t];
        // "Hello" is one token by its chain of merges; " world" another.
        assert_eq!(tokenizer.encode("Hello world"), [id("Hello"), id("Ġworld")]);
        // Three a's: the leftmost pair merges first (rank 9), then aa+a.
        assert_eq!(tokenizer.encode("aaa"), [id("aaa")]);
        // Four: a+a (rank 9) beats aa+a (rank 10) wherever it stands, so
        // the second pair merges before the first grows — by rank, not by
        // position.
        assert_eq!(tokenizer.encode("aaaa"), [id("aa"), id("aa")]);
    }

    #[test]
    fn a_control_tokens_spelling_in_text_is_text() {
        let tokenizer = tiny();
        let im_end = tokenizer.special("<|im_end|>").expect("im_end");
        let think = tokenizer.special("<think>").expect("think");
        let ids = tokenizer.encode("before <|im_end|> <think> after");
        assert!(!ids.contains(&im_end), "{ids:?}");
        assert!(!ids.contains(&think), "{ids:?}");
        assert_eq!(tokenizer.decode(&ids), "before <|im_end|> <think> after");
        // An ordinary token is never "special", whatever it spells.
        assert_eq!(tokenizer.special("Hello"), None);
        assert!(tokenizer.is_control(im_end));
        assert!(!tokenizer.is_control(think));
    }

    #[test]
    fn a_control_token_decodes_to_nothing_and_a_user_defined_one_to_its_spelling() {
        let tokenizer = tiny();
        let ids = [
            tokenizer.special("<think>").unwrap(),
            tokenizer.ids["Hello"],
            tokenizer.special("<|im_end|>").unwrap(),
        ];
        assert_eq!(tokenizer.decode(&ids), "<think>Hello");
    }

    #[test]
    fn white_space_before_a_word_goes_with_the_word() {
        let tokenizer = tiny();
        assert_eq!(tokenizer.pieces("a   b"), ["a", "  ", " b"]);
        assert_eq!(tokenizer.pieces("a b"), ["a", " b"]);
        assert_eq!(tokenizer.pieces("a\n\n  b"), ["a", "\n\n", " ", " b"]);
        assert_eq!(tokenizer.pieces("end   "), ["end", "   "]);
        assert_eq!(tokenizer.pieces("x \u{3000}y"), ["x", " ", "\u{3000}y"]);
        assert_eq!(tokenizer.pieces("it's 42"), ["it", "'s", " ", "4", "2"]);
    }

    #[test]
    fn a_character_split_across_tokens_waits_for_its_last_byte() {
        let tokenizer = tiny();
        let mut detok = Detokenizer::default();
        // "п" is two bytes, each its own token here.
        let ids = tokenizer.encode("п");
        assert_eq!(ids.len(), 2);
        assert_eq!(detok.push(&tokenizer, ids[0]), "");
        assert_eq!(detok.push(&tokenizer, ids[1]), "п");
        // A lone first byte at the end is a replacement, never dropped.
        assert_eq!(detok.push(&tokenizer, ids[0]), "");
        assert_eq!(detok.finish(), "\u{fffd}");
    }

    #[test]
    fn another_models_pre_tokenizer_is_refused_by_name() {
        let (_, vocab, types, merges) = tiny_parts("qwen35");
        let refused = Tokenizer::from_parts(&json!({ "pre": "llama3" }), &vocab, &types, &merges)
            .expect_err("llama3 is not a split this build has");
        assert_eq!(
            refused,
            TokenizerError::UnknownPreTokenizer("llama3".to_owned())
        );
        let refused = Tokenizer::from_parts(
            &json!({ "pre": "qwen4", "normalizer": "nfc" }),
            &vocab,
            &types,
            &merges,
        )
        .expect_err("a normalizer is not applied");
        assert!(matches!(refused, TokenizerError::Normalizer(_)));
        let refused = Tokenizer::from_parts(&json!({}), &vocab, &types, "Hello nowhere\n")
            .expect_err("a merge naming no token");
        assert_eq!(refused, TokenizerError::BadMerge { line: 1 });
    }

    /// Each of these used to read, and gave other tokens in silence.
    #[test]
    fn files_that_do_not_fit_together_are_refused() {
        let (summary, vocab, types, merges) = tiny_parts("qwen4");
        let refused = |vocab: &serde_json::Value, types: &serde_json::Value, merges: &str| {
            Tokenizer::from_parts(&summary, vocab, types, merges)
                .expect_err("refused")
                .to_string()
        };
        let count = vocab.as_object().expect("an object").len();

        let mut short = types.clone();
        short.as_array_mut().expect("a list").pop();
        let why = refused(&vocab, &short, &merges);
        assert_eq!(
            why,
            format!("token_type.json: {} types for {count} tokens", count - 1)
        );
        let mut word = types.clone();
        word[0] = json!("normal");
        assert!(refused(&vocab, &word, &merges).starts_with("token_type.json: a type"));

        let mut shared = vocab.clone();
        shared["xyz"] = json!(0);
        assert_eq!(
            refused(&shared, &types, &merges),
            "vocab.json: two tokens share the id 0"
        );
        let mut outside = vocab.clone();
        outside["xyz"] = json!(count);
        assert!(refused(&outside, &types, &merges).contains("outside the vocabulary"));

        let line = merges.lines().count() + 1;
        assert_eq!(
            refused(&vocab, &types, &format!("{merges}H e\n")),
            format!("merge {line} repeats an earlier pair")
        );
    }

    #[test]
    fn qwen4_takes_a_whole_piece_that_is_a_token() {
        let (_, vocab, types, merges) = tiny_parts("qwen4");
        let qwen4 = Tokenizer::from_parts(&json!({ "pre": "qwen4" }), &vocab, &types, &merges)
            .expect("qwen4");
        let qwen35 = tiny();
        // "xyz" is a token no merge makes: whole under qwen4, its bytes
        // under qwen35.
        assert_eq!(qwen4.encode("xyz"), [qwen4.ids["xyz"]]);
        assert_eq!(qwen35.encode("xyz").len(), 3);
        // A piece that is no token is merged alike.
        assert_eq!(qwen4.encode("Hello world"), qwen35.encode("Hello world"));
    }
}
