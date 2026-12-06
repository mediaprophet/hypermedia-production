# `crates/provenance-stego-physical`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Compact, error-corrected creation-tree anchors for manufacture and inspection._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `crc8` | 1 | `crates/provenance-stego-physical/src/lib.rs:29` | - |  |
| `impl CreationTreeAnchor::to_bytes` | 1 | `crates/provenance-stego-physical/src/lib.rs:41` | - |  |
| `impl CreationTreeAnchor::from_bytes` | 1 | `crates/provenance-stego-physical/src/lib.rs:55` | - |  |
| `multiply` | 2 | `crates/provenance-stego-physical/src/lib.rs:81` | - |  |
| `inverse` | 1 | `crates/provenance-stego-physical/src/lib.rs:93` | - |  |
| `evaluate` | 2 | `crates/provenance-stego-physical/src/lib.rs:106` | - |  |
| `channel_slot` | 1 | `crates/provenance-stego-physical/src/lib.rs:111` | - |  |
| `encode_anchor` | 1 | `crates/provenance-stego-physical/src/lib.rs:116` | - | Encode the anchor in a 512-bit RS(64,32) block with fixed zero padding. |
| `decode_anchor` | 1 | `crates/provenance-stego-physical/src/lib.rs:129` | - | Decode a framed RS block. Missing or low-confidence symbols are erasures. |
| `decode_message` | 2 | `crates/provenance-stego-physical/src/lib.rs:147` | - |  |
| `recovers_184_bits_from_19_erasures_and_six_symbol_errors` | 0 | `crates/provenance-stego-physical/src/lib.rs:230` | - |  |
| `rejects_invalid_framing_and_excessive_erasures` | 0 | `crates/provenance-stego-physical/src/lib.rs:240` | - |  |
