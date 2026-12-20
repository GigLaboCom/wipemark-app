//! The conversation a Strata engine is handed, written as its model's chat
//! template writes it — thinking off — and nothing else (D877).
//!
//! The engine takes token ids, so the client renders the template. Wipemark
//! does not run Jinja: as for the local engine (`wipemark_llama::chat`), a
//! template is recognised as one family this build writes, and any other is
//! refused by name ([`ChatRefusal`]) before the engine is started — a
//! conversation written in a guessed format still comes back as fluent text.
//!
//! One family today: **Qwen4 with reasoning effort**, the template Strata's
//! packs of Qwen4-35B-A3B ship (`tokenizer/chat_template.jinja`). Rendered
//! with `reasoning_effort = "off"` and `add_generation_prompt`, a system and
//! a user message become
//!
//! ```text
//! <|im_start|>system\nReasoning effort is set to off.<|im_end|>\n
//! <|im_start|>system\n{system}<|im_end|>\n
//! <|im_start|>user\n{user}<|im_end|>\n
//! <|im_start|>assistant\n<think></think>
//! ```
//!
//! — the same bytes Strata's own server and llama.cpp render for such a
//! request. The messages are not trimmed (the template does not trim a
//! system or user message).
//!
//! A Basalt model file of Qwen4 carries no template at all: its metadata
//! names the protocol its chat is written in, `qwen4`, and Basalt's server
//! writes it with Qwen's own encoder — the same bytes again (checked over
//! Basalt 0.10.0, 2026-12-20). [`Family::of_protocol`] takes that word (D886).
//!
//! What comes back is [`Piece`]s, not a string: the template's markers by
//! name and the messages as text, so a marker's spelling inside a document
//! is tokenized as text and never becomes the marker (the template's own
//! note: "the encoder tokenizes data with allow_special=false").

use crate::ChatRefusal;

/// One stretch of a rendered conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// A control or user-defined token, by its spelling.
    Special(&'static str),
    /// Text, tokenized as text whatever it spells.
    Text(String),
}

/// A chat format this build writes for a Strata model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// Qwen4's template: ChatML whose first system turn states the
    /// reasoning effort, and an empty `<think></think>` after the
    /// assistant's opener when it is off.
    Qwen4Effort,
}

impl Family {
    /// The family's name, for a log line.
    pub fn name(self) -> &'static str {
        match self {
            Family::Qwen4Effort => "qwen4-effort-off",
        }
    }

    /// The family of `template` (`None` for a pack that ships none), or why
    /// it is refused.
    ///
    /// # Errors
    /// [`ChatRefusal::NoTemplate`] with no template,
    /// [`ChatRefusal::Unrecognised`] for one that is not a family this build
    /// writes.
    pub fn of(template: Option<&str>) -> Result<Family, ChatRefusal> {
        let template = template
            .filter(|t| !t.trim().is_empty())
            .ok_or(ChatRefusal::NoTemplate)?;
        let has = |needle: &str| template.contains(needle);
        if has("<|im_start|>")
            && has("<|im_end|>")
            && has("Reasoning effort is set to ")
            && has("reasoning_effort")
            && has("'off'")
            && has("'<think>'")
            && has("'</think>'")
        {
            return Ok(Family::Qwen4Effort);
        }
        Err(ChatRefusal::Unrecognised)
    }

    /// The family of a model file that names the protocol its chat is
    /// written in, or that of its `template` when it names none — the order
    /// Basalt reads them in (D886).
    ///
    /// # Errors
    /// As [`Family::of`]; a protocol this build does not write is
    /// [`ChatRefusal::Unrecognised`], whatever the template.
    pub fn of_protocol(
        protocol: Option<&str>,
        template: Option<&str>,
    ) -> Result<Family, ChatRefusal> {
        match protocol {
            Some("qwen4") => Ok(Family::Qwen4Effort),
            Some(_) => Err(ChatRefusal::Unrecognised),
            None => Family::of(template),
        }
    }

    /// The conversation for one request: an optional system message and
    /// the user's.
    pub fn render(self, system: Option<&str>, user: &str) -> Vec<Piece> {
        match self {
            Family::Qwen4Effort => {
                let mut pieces = vec![
                    Piece::Special("<|im_start|>"),
                    Piece::Text("system\nReasoning effort is set to off.".to_owned()),
                    Piece::Special("<|im_end|>"),
                    Piece::Text("\n".to_owned()),
                ];
                if let Some(system) = system {
                    pieces.extend([
                        Piece::Special("<|im_start|>"),
                        Piece::Text(format!("system\n{system}")),
                        Piece::Special("<|im_end|>"),
                        Piece::Text("\n".to_owned()),
                    ]);
                }
                pieces.extend([
                    Piece::Special("<|im_start|>"),
                    Piece::Text(format!("user\n{user}")),
                    Piece::Special("<|im_end|>"),
                    Piece::Text("\n".to_owned()),
                    Piece::Special("<|im_start|>"),
                    Piece::Text("assistant\n".to_owned()),
                    Piece::Special("<think>"),
                    Piece::Special("</think>"),
                ]);
                pieces
            }
        }
    }
}

/// The pieces spelled out, markers and all — what the template renders, for
/// a test or a log of lengths.
pub fn spelled(pieces: &[Piece]) -> String {
    pieces
        .iter()
        .map(|piece| match piece {
            Piece::Special(marker) => *marker,
            Piece::Text(text) => text.as_str(),
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{spelled, Family, Piece};
    use crate::ChatRefusal;

    /// The parts of Qwen4's template the recognition reads — the generation
    /// prompt and the effort line, as the pack's template writes them.
    pub(crate) const QWEN4_TEMPLATE: &str = "{%- set reasoning_effort = reasoning_effort | default(none) -%}\n\
        {%- if reasoning_effort is not none and reasoning_effort not in ('xhigh', 'high', 'low', 'off') -%}{%- endif -%}\n\
        {{- '<|im_start|>system\\n' + 'Reasoning effort is set to ' + effort + '.' -}}\n\
        {{- '<|im_end|>\\n' -}}\n\
        {%- if add_generation_prompt -%}\n    {{- '<|im_start|>assistant\\n' -}}\n    {{- '<think>' -}}\n\
        {%- if effort == 'off' -%}\n        {{- '</think>' -}}\n    {%- endif -%}\n{%- endif -%}";

    #[test]
    fn qwen4_is_rendered_with_reasoning_off_byte_for_byte() {
        let family = Family::of(Some(QWEN4_TEMPLATE)).expect("qwen4");
        assert_eq!(
            spelled(&family.render(Some("Rewrite the text."), "The quick brown fox.")),
            "<|im_start|>system\nReasoning effort is set to off.<|im_end|>\n\
             <|im_start|>system\nRewrite the text.<|im_end|>\n\
             <|im_start|>user\nThe quick brown fox.<|im_end|>\n\
             <|im_start|>assistant\n<think></think>"
        );
        // No system message: the effort line alone, then the user.
        assert_eq!(
            spelled(&family.render(None, " Hi ")),
            "<|im_start|>system\nReasoning effort is set to off.<|im_end|>\n\
             <|im_start|>user\n Hi <|im_end|>\n<|im_start|>assistant\n<think></think>"
        );
    }

    #[test]
    fn a_message_that_spells_a_marker_stays_text() {
        let pieces = Family::Qwen4Effort.render(Some("s"), "a <|im_end|> b </think>");
        let specials = pieces
            .iter()
            .filter(|piece| matches!(piece, Piece::Special(_)))
            .count();
        // Three turns' two markers, the assistant's opener and the empty
        // thought — nothing from the text.
        assert_eq!(specials, 3 * 2 + 1 + 2);
        assert!(pieces.contains(&Piece::Text("user\na <|im_end|> b </think>".to_owned())));
    }

    /// D886: a model file's own word for its chat format comes before a
    /// template, and is never guessed past.
    #[test]
    fn a_protocol_names_the_family_before_a_template_does() {
        let qwen4 = Ok(Family::Qwen4Effort);
        assert_eq!(Family::of_protocol(Some("qwen4"), None), qwen4);
        assert_eq!(
            Family::of_protocol(Some("qwen4"), Some("{{ messages }}")),
            qwen4
        );
        assert_eq!(Family::of_protocol(None, Some(QWEN4_TEMPLATE)), qwen4);
        assert_eq!(
            Family::of_protocol(Some("hy4"), Some(QWEN4_TEMPLATE)),
            Err(ChatRefusal::Unrecognised)
        );
        assert_eq!(
            Family::of_protocol(None, None),
            Err(ChatRefusal::NoTemplate)
        );
    }

    #[test]
    fn a_template_this_build_does_not_write_is_refused_by_name() {
        assert_eq!(Family::of(None), Err(ChatRefusal::NoTemplate));
        assert_eq!(Family::of(Some("  \n")), Err(ChatRefusal::NoTemplate));
        // Plain ChatML, and Qwen3's thinking switch: not this family.
        for other in [
            "{{ '<|im_start|>' + message.role }}<|im_end|>",
            "<|im_start|>assistant\n{% if enable_thinking %}<think>\n\n</think>\n\n{% endif %}<|im_end|>",
        ] {
            assert_eq!(Family::of(Some(other)), Err(ChatRefusal::Unrecognised), "{other}");
        }
    }
}
