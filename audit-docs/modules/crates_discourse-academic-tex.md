# `crates/discourse-academic-tex`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Academic bibliography utilities: identifier parsing, format conversion, and audit._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `audit_bib` | 1 | `crates/discourse-academic-tex/src/bibliography/audit.rs:42` | - | Run audit rules over a [`BibFile`]. |
| `audit_entry_fields` | 2 | `crates/discourse-academic-tex/src/bibliography/audit.rs:121` | - |  |
| `test_audit_duplicates` | 0 | `crates/discourse-academic-tex/src/bibliography/audit.rs:174` | - |  |
| `scrub` | 1 | `crates/discourse-academic-tex/src/bibliography/identifiers.rs:24` | - |  |
| `percent_decode` | 1 | `crates/discourse-academic-tex/src/bibliography/identifiers.rs:35` | - |  |
| `looks_like_doi` | 1 | `crates/discourse-academic-tex/src/bibliography/identifiers.rs:55` | - |  |
| `looks_like_arxiv` | 1 | `crates/discourse-academic-tex/src/bibliography/identifiers.rs:65` | - |  |
| `arxiv_body` | 1 | `crates/discourse-academic-tex/src/bibliography/identifiers.rs:82` | - |  |
| `parse_identifier` | 1 | `crates/discourse-academic-tex/src/bibliography/identifiers.rs:92` | - | Parse any pasted identifier into a normalized [`Ident`]. |
| `doi_forms` | 0 | `crates/discourse-academic-tex/src/bibliography/identifiers.rs:186` | - |  |
| `arxiv_forms` | 0 | `crates/discourse-academic-tex/src/bibliography/identifiers.rs:206` | - |  |
| `pubmed_forms` | 0 | `crates/discourse-academic-tex/src/bibliography/identifiers.rs:222` | - |  |
| `sniff` | 1 | `crates/discourse-academic-tex/src/bibliography/import.rs:19` | - | Sniff source format: JSON openers -> CSL-JSON, `TY  -` tagged lines -> RIS. |
| `bibval` | 1 | `crates/discourse-academic-tex/src/bibliography/import.rs:36` | - | BibTeX-safe value: braces kept balanced. |
| `emit` | 3 | `crates/discourse-academic-tex/src/bibliography/import.rs:58` | - | Emit `@kind{key, fields…}` from `(name, value)` pairs. |
| `year_of` | 1 | `crates/discourse-academic-tex/src/bibliography/import.rs:70` | - | First 4-digit run. |
| `norm_title` | 1 | `crates/discourse-academic-tex/src/bibliography/import.rs:78` | - | Normalized title for duplicate detection. |
| `csl_kind` | 1 | `crates/discourse-academic-tex/src/bibliography/import.rs:87` | - |  |
| `csl_names` | 2 | `crates/discourse-academic-tex/src/bibliography/import.rs:110` | - |  |
| `csl_to_bibtex` | 2 | `crates/discourse-academic-tex/src/bibliography/import.rs:135` | - |  |
| `ris_kind` | 1 | `crates/discourse-academic-tex/src/bibliography/import.rs:265` | - |  |
| `ris_entries` | 1 | `crates/discourse-academic-tex/src/bibliography/import.rs:278` | - |  |
| `flush` | 6 | `crates/discourse-academic-tex/src/bibliography/import.rs:285` | - |  |
| `convert` | 1 | `crates/discourse-academic-tex/src/bibliography/import.rs:384` | - | Convert source buffer (CSL-JSON or RIS) to BibTeX entries. |
| `test_sniff` | 0 | `crates/discourse-academic-tex/src/bibliography/import.rs:412` | - |  |
| `test_ris_conversion` | 0 | `crates/discourse-academic-tex/src/bibliography/import.rs:418` | - |  |
| `req` | 1 | `crates/discourse-academic-tex/src/catalog.rs:54` | - |  |
| `opt` | 1 | `crates/discourse-academic-tex/src/catalog.rs:60` | - |  |
| `lbl` | 1 | `crates/discourse-academic-tex/src/catalog.rs:66` | - |  |
| `key` | 1 | `crates/discourse-academic-tex/src/catalog.rs:72` | - |  |
| `file` | 1 | `crates/discourse-academic-tex/src/catalog.rs:78` | - |  |
| `len` | 1 | `crates/discourse-academic-tex/src/catalog.rs:84` | - |  |
| `col` | 1 | `crates/discourse-academic-tex/src/catalog.rs:90` | - |  |
| `mth` | 1 | `crates/discourse-academic-tex/src/catalog.rs:96` | - |  |
| `cmd` | 4 | `crates/discourse-academic-tex/src/catalog.rs:103` | - |  |
| `env` | 4 | `crates/discourse-academic-tex/src/catalog.rs:118` | - |  |
| `dcmd` | 4 | `crates/discourse-academic-tex/src/catalog.rs:133` | - |  |
| `denv` | 4 | `crates/discourse-academic-tex/src/catalog.rs:148` | - |  |
| `catalog` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1693` | - | The full catalog, sorted by [`CommandSpec::name`]. |
| `find_prefix` | 1 | `crates/discourse-academic-tex/src/catalog.rs:1698` | - | Commands and environments whose `name` starts with `prefix` (case-sensitive). |
| `find_exact` | 1 | `crates/discourse-academic-tex/src/catalog.rs:1708` | - | Exact lookup by `name` (case-sensitive). |
| `packages` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1716` | - | Distinct package names present in the catalog, sorted. |
| `environments` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1724` | - | The catalog entries that are environments (`\begin{name}`…`\end{name}`). |
| `catalog_is_large_enough` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1733` | - |  |
| `catalog_is_sorted_and_unique` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1738` | - |  |
| `every_env_is_reachable_via_environments` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1750` | - |  |
| `find_prefix_finds_subsection_family` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1761` | - |  |
| `packages_include_core_packages` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1769` | - |  |
| `find_exact_hits_and_misses` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1781` | - |  |
| `every_entry_has_a_doc_line` | 0 | `crates/discourse-academic-tex/src/catalog.rs:1787` | - |  |
| `full_discourse_pipeline_smoke` | 0 | `crates/discourse-academic-tex/src/lib.rs:35` | - |  |
| `propose_edits` | 2 | `crates/discourse-academic-tex/src/review/ai_repair.rs:45` | - | Propose a set of deterministic line edits to repair document structure. |
| `insert_before_edit` | 5 | `crates/discourse-academic-tex/src/review/ai_repair.rs:144` | - |  |
| `stray_end_edit` | 4 | `crates/discourse-academic-tex/src/review/ai_repair.rs:160` | - |  |
| `apply_edits` | 2 | `crates/discourse-academic-tex/src/review/ai_repair.rs:186` | - | Apply a sequence of edits bottom-up so line numbers remain stable. |
| `has_later_end` | 3 | `crates/discourse-academic-tex/src/review/ai_repair.rs:230` | - |  |
| `op_rank` | 1 | `crates/discourse-academic-tex/src/review/ai_repair.rs:235` | - |  |
| `source_hash` | 1 | `crates/discourse-academic-tex/src/review/ai_repair.rs:243` | - |  |
| `line_at` | 2 | `crates/discourse-academic-tex/src/review/ai_repair.rs:249` | - |  |
| `eof_anchor` | 1 | `crates/discourse-academic-tex/src/review/ai_repair.rs:253` | - |  |
| `parse_unclosed_begin` | 1 | `crates/discourse-academic-tex/src/review/ai_repair.rs:261` | - |  |
| `parse_end_mismatch` | 1 | `crates/discourse-academic-tex/src/review/ai_repair.rs:268` | - |  |
| `parse_stray_end` | 1 | `crates/discourse-academic-tex/src/review/ai_repair.rs:275` | - |  |
| `unclosed_envs_close_innermost_first` | 0 | `crates/discourse-academic-tex/src/review/ai_repair.rs:287` | - |  |
| `end_mismatch_replaces_wrong_env_name` | 0 | `crates/discourse-academic-tex/src/review/ai_repair.rs:303` | - |  |
| `stray_end_deletes_line` | 0 | `crates/discourse-academic-tex/src/review/ai_repair.rs:316` | - |  |
| `impl TeXDiagnostic::new` | 1 | `crates/discourse-academic-tex/src/review/logrules.rs:25` | - |  |
| `enrich_diagnostics` | 2 | `crates/discourse-academic-tex/src/review/logrules.rs:152` | - | Enrich diagnostic items in place. |
| `fill` | 2 | `crates/discourse-academic-tex/src/review/logrules.rs:169` | - |  |
| `extract_quoted` | 1 | `crates/discourse-academic-tex/src/review/logrules.rs:175` | - |  |
| `extract_command` | 1 | `crates/discourse-academic-tex/src/review/logrules.rs:184` | - |  |
| `suggested_package` | 2 | `crates/discourse-academic-tex/src/review/logrules.rs:197` | - |  |
| `undefined_command_gets_hint` | 0 | `crates/discourse-academic-tex/src/review/logrules.rs:212` | - |  |
| `emergency_stop_is_cascade` | 0 | `crates/discourse-academic-tex/src/review/logrules.rs:224` | - |  |
| `global_snippets_path` | 0 | `crates/discourse-academic-tex/src/review/snippets.rs:87` | - | Global snippets path: `$ACADEMIC_TEX_HOME/snippets.json`, else `~/.academic-tex/snippets.json`. |
| `parse_snippets` | 2 | `crates/discourse-academic-tex/src/review/snippets.rs:101` | - | Parse a snippet JSON string: accepts `[{trigger,body,...}]` or `{trigger: body}` / `{trigger: {body,...}}`. |
| `read_snippets_file` | 2 | `crates/discourse-academic-tex/src/review/snippets.rs:152` | - | Read a snippet file bounded; missing or invalid returns empty vec. |
| `load_snippets` | 1 | `crates/discourse-academic-tex/src/review/snippets.rs:165` | - | Load and merge all snippets given an optional project directory root. |
| `expand` | 1 | `crates/discourse-academic-tex/src/review/snippets.rs:196` | - | Render `body`: `${n:default}` -> `default`, `$n` -> removed; caret lands |
| `expands_defaults_and_caret` | 0 | `crates/discourse-academic-tex/src/review/snippets.rs:247` | - |  |
| `dollar_one_wins_over_zero` | 0 | `crates/discourse-academic-tex/src/review/snippets.rs:254` | - |  |
| `bare_tabstops_drop` | 0 | `crates/discourse-academic-tex/src/review/snippets.rs:261` | - |  |
| `malformed_files_are_empty_not_fatal` | 0 | `crates/discourse-academic-tex/src/review/snippets.rs:268` | - |  |
| `builtins_are_available` | 0 | `crates/discourse-academic-tex/src/review/snippets.rs:275` | - |  |
| `occurrences` | 2 | `crates/discourse-academic-tex/src/review/suggest.rs:45` | - |  |
| `context_ok` | 5 | `crates/discourse-academic-tex/src/review/suggest.rs:52` | - |  |
| `resolve` | 2 | `crates/discourse-academic-tex/src/review/suggest.rs:59` | - | Resolve anchor against source text. |
| `context_around` | 3 | `crates/discourse-academic-tex/src/review/suggest.rs:77` | - | Capture context around a range in `src` on char boundaries. |
| `apply_suggestion` | 2 | `crates/discourse-academic-tex/src/review/suggest.rs:89` | - | Apply a suggestion to `src`, returning the new source if uniquely anchored. |
| `propose_then_apply` | 0 | `crates/discourse-academic-tex/src/review/suggest.rs:112` | - |  |
| `anchor_survives_prefix_shift` | 0 | `crates/discourse-academic-tex/src/review/suggest.rs:127` | - |  |
| `stale_returns_err` | 0 | `crates/discourse-academic-tex/src/review/suggest.rs:142` | - |  |
| `impl BibEntry::field` | 2 | `crates/discourse-academic-tex/src/texparse/bib.rs:22` | - | Case-insensitive field lookup. |
| `impl BibFile::get` | 2 | `crates/discourse-academic-tex/src/texparse/bib.rs:45` | - | Entry lookup by key (exact match). |
| `parse_bib` | 1 | `crates/discourse-academic-tex/src/texparse/bib.rs:51` | - | Parse a `.bib` source string. Always returns a file object; problems land in `issues`. |
| `impl Parser::run` | 1 | `crates/discourse-academic-tex/src/texparse/bib.rs:72` | - |  |
| `impl Parser::cur` | 1 | `crates/discourse-academic-tex/src/texparse/bib.rs:95` | - |  |
| `impl Parser::pos` | 1 | `crates/discourse-academic-tex/src/texparse/bib.rs:102` | - |  |
| `impl Parser::issue` | 2 | `crates/discourse-academic-tex/src/texparse/bib.rs:129` | - |  |
| `impl Parser::issue_at` | 3 | `crates/discourse-academic-tex/src/texparse/bib.rs:134` | - |  |
| `impl Parser::skip_ws` | 1 | `crates/discourse-academic-tex/src/texparse/bib.rs:138` | - |  |
| `impl Parser::skip_ws_and_comments` | 1 | `crates/discourse-academic-tex/src/texparse/bib.rs:144` | - |  |
| `impl Parser::ident` | 1 | `crates/discourse-academic-tex/src/texparse/bib.rs:157` | - |  |
| `impl Parser::open_delim` | 1 | `crates/discourse-academic-tex/src/texparse/bib.rs:174` | - |  |
| `impl Parser::comment_entry` | 2 | `crates/discourse-academic-tex/src/texparse/bib.rs:189` | - |  |
| `impl Parser::preamble_body` | 3 | `crates/discourse-academic-tex/src/texparse/bib.rs:205` | - |  |
| `impl Parser::bib_entry` | 3 | `crates/discourse-academic-tex/src/texparse/bib.rs:237` | - |  |
| `impl Parser::value` | 1 | `crates/discourse-academic-tex/src/texparse/bib.rs:321` | - |  |
| `impl Parser::quoted` | 2 | `crates/discourse-academic-tex/src/texparse/bib.rs:377` | - |  |
| `impl Parser::braced` | 2 | `crates/discourse-academic-tex/src/texparse/bib.rs:407` | - |  |
| `impl Parser::skip_balanced` | 3 | `crates/discourse-academic-tex/src/texparse/bib.rs:444` | - |  |
| `basic_entry` | 0 | `crates/discourse-academic-tex/src/texparse/bib.rs:470` | - |  |
| `strings_and_concat` | 0 | `crates/discourse-academic-tex/src/texparse/bib.rs:489` | - |  |
| `quoted_values_and_comments` | 0 | `crates/discourse-academic-tex/src/texparse/bib.rs:510` | - |  |
| `parens_delimiters` | 0 | `crates/discourse-academic-tex/src/texparse/bib.rs:520` | - |  |
| `malformed_recovers` | 0 | `crates/discourse-academic-tex/src/texparse/bib.rs:527` | - |  |
| `hostile_never_panics` | 0 | `crates/discourse-academic-tex/src/texparse/bib.rs:535` | - |  |
| `impl DepKind::default_ext` | 1 | `crates/discourse-academic-tex/src/texparse/graph.rs:36` | - |  |
| `extract_deps` | 1 | `crates/discourse-academic-tex/src/texparse/graph.rs:57` | - | Extract every file-level dependency reference from `src`. |
| `resolve` | 2 | `crates/discourse-academic-tex/src/texparse/graph.rs:124` | - |  |
| `build` | 1 | `crates/discourse-academic-tex/src/texparse/graph.rs:149` | - |  |
| `declares_document_class` | 1 | `crates/discourse-academic-tex/src/texparse/graph.rs:202` | - |  |
| `file_arg` | 4 | `crates/discourse-academic-tex/src/texparse/graph.rs:208` | - |  |
| `push_dep` | 4 | `crates/discourse-academic-tex/src/texparse/graph.rs:229` | - |  |
| `canon` | 1 | `crates/discourse-academic-tex/src/texparse/graph.rs:240` | - |  |
| `file_name_lossy` | 1 | `crates/discourse-academic-tex/src/texparse/graph.rs:244` | - |  |
| `dep` | 3 | `crates/discourse-academic-tex/src/texparse/graph.rs:254` | - |  |
| `extracts_all_dep_kinds` | 0 | `crates/discourse-academic-tex/src/texparse/graph.rs:263` | - |  |
| `lex` | 1 | `crates/discourse-academic-tex/src/texparse/lex.rs:44` | - | Tokenize `src`. Never fails: every byte lands in some token. |
| `bump` | 3 | `crates/discourse-academic-tex/src/texparse/lex.rs:50` | - |  |
| `kinds` | 1 | `crates/discourse-academic-tex/src/texparse/lex.rs:188` | - |  |
| `commands_and_groups` | 0 | `crates/discourse-academic-tex/src/texparse/lex.rs:193` | - |  |
| `comments_eat_to_eol` | 0 | `crates/discourse-academic-tex/src/texparse/lex.rs:210` | - |  |
| `positions_are_one_based` | 0 | `crates/discourse-academic-tex/src/texparse/lex.rs:224` | - |  |
| `math_shift_and_brackets` | 0 | `crates/discourse-academic-tex/src/texparse/lex.rs:234` | - |  |
| `hostile_input_never_panics` | 0 | `crates/discourse-academic-tex/src/texparse/lex.rs:250` | - |  |
| `impl Magic::engine_hint` | 1 | `crates/discourse-academic-tex/src/texparse/magic.rs:32` | - | Normalised build engine hinted by `program`/`ts-program`, falling back to `% !BIB program`. |
| `parse` | 1 | `crates/discourse-academic-tex/src/texparse/magic.rs:64` | - | Read magic-comment header of a `.tex` source. |
| `directive` | 1 | `crates/discourse-academic-tex/src/texparse/magic.rs:93` | - |  |
| `assign` | 4 | `crates/discourse-academic-tex/src/texparse/magic.rs:113` | - |  |
| `floor_boundary` | 2 | `crates/discourse-academic-tex/src/texparse/magic.rs:140` | - |  |
| `tex_directives` | 0 | `crates/discourse-academic-tex/src/texparse/magic.rs:153` | - |  |
| `bib_directives` | 0 | `crates/discourse-academic-tex/src/texparse/magic.rs:167` | - |  |
| `analyze` | 1 | `crates/discourse-academic-tex/src/texparse/stats.rs:41` | - | Compute stats for `.tex` source `src` in single O(n) pass. |
| `is_section` | 1 | `crates/discourse-academic-tex/src/texparse/stats.rs:139` | - |  |
| `is_math_env` | 1 | `crates/discourse-academic-tex/src/texparse/stats.rs:152` | - |  |
| `plain_text_words_chars_lines` | 0 | `crates/discourse-academic-tex/src/texparse/stats.rs:165` | - |  |
| `inline_math_skipped_but_counted` | 0 | `crates/discourse-academic-tex/src/texparse/stats.rs:174` | - |  |
| `parse_structure` | 1 | `crates/discourse-academic-tex/src/texparse/structure.rs:92` | - | Lex `src` and extract its structure. Always succeeds — malformed input lands in `issues`. |
| `end_pos` | 1 | `crates/discourse-academic-tex/src/texparse/structure.rs:350` | - |  |
| `skip_ws` | 2 | `crates/discourse-academic-tex/src/texparse/structure.rs:358` | - |  |
| `opt_arg` | 2 | `crates/discourse-academic-tex/src/texparse/structure.rs:369` | - |  |
| `group_text` | 4 | `crates/discourse-academic-tex/src/texparse/structure.rs:402` | - |  |
| `push_surface` | 2 | `crates/discourse-academic-tex/src/texparse/structure.rs:463` | - |  |
| `full_document` | 0 | `crates/discourse-academic-tex/src/texparse/structure.rs:492` | - |  |
| `unclosed_environments_reported` | 0 | `crates/discourse-academic-tex/src/texparse/structure.rs:525` | - |  |
| `impl std::fmt::Display for PdfError::fmt` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:18` | - |  |
| `be16` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:25` | - |  |
| `be32` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:28` | - |  |
| `be16s` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:36` | - |  |
| `impl Ttf::parse` | 1 | `crates/discourse-academic-tex/src/texpdf.rs:55` | - | Parse TrueType table directory + consumed tables. |
| `impl Ttf::gid` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:158` | - | Unicode scalar -> glyph ID (0 = .notdef). |
| `impl Ttf::advance` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:176` | - | Advance width of a glyph in font units. |
| `impl Ttf::char_width` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:181` | - | Advance width of a character in font units (0 for .notdef). |
| `impl Ttf::scale` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:186` | - | Font-units -> pt scale at `size` pt. |
| `impl Ttf::width_pt` | 3 | `crates/discourse-academic-tex/src/texpdf.rs:191` | - | Advance of `c` in pt at `size`. |
| `name_string` | 4 | `crates/discourse-academic-tex/src/texpdf.rs:196` | - |  |
| `cmap12_lookup` | 4 | `crates/discourse-academic-tex/src/texpdf.rs:244` | - |  |
| `cmap4_lookup` | 4 | `crates/discourse-academic-tex/src/texpdf.rs:266` | - |  |
| `impl Page::new` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:323` | - |  |
| `impl Page::text` | 6 | `crates/discourse-academic-tex/src/texpdf.rs:331` | - |  |
| `impl Page::rule` | 5 | `crates/discourse-academic-tex/src/texpdf.rs:340` | - |  |
| `impl Doc::new` | 0 | `crates/discourse-academic-tex/src/texpdf.rs:370` | - |  |
| `impl Doc::font` | 4 | `crates/discourse-academic-tex/src/texpdf.rs:378` | - |  |
| `impl Doc::add_page` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:383` | - |  |
| `impl Doc::save` | 1 | `crates/discourse-academic-tex/src/texpdf.rs:388` | - | Serialize document to valid PDF 1.5 format. |
| `impl Doc::save_tagged` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:393` | - | Serialize a tagged text document with embedded fonts and tagged reading order. |
| `impl Doc::save_tagged_with_page_layout` | 3 | `crates/discourse-academic-tex/src/texpdf.rs:399` | - | Preserve the authoring recipe for lossless reflow with the same retained font. |
| `impl Doc::save_tagged_inner` | 3 | `crates/discourse-academic-tex/src/texpdf.rs:421` | - |  |
| `impl Doc::save_inner` | 3 | `crates/discourse-academic-tex/src/texpdf.rs:457` | - |  |
| `impl Default for Doc::default` | 0 | `crates/discourse-academic-tex/src/texpdf.rs:640` | - |  |
| `out_as_string` | 1 | `crates/discourse-academic-tex/src/texpdf.rs:645` | - |  |
| `impl std::fmt::Write for OutString<'_>::write_str` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:652` | - |  |
| `stream` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:658` | - |  |
| `widths_array` | 1 | `crates/discourse-academic-tex/src/texpdf.rs:667` | - |  |
| `tounicode_stream` | 1 | `crates/discourse-academic-tex/src/texpdf.rs:682` | - |  |
| `unicode_stream` | 1 | `crates/discourse-academic-tex/src/texpdf.rs:693` | - |  |
| `page_stream` | 1 | `crates/discourse-academic-tex/src/texpdf.rs:713` | - |  |
| `write_text_run` | 2 | `crates/discourse-academic-tex/src/texpdf.rs:727` | - |  |
| `text_string` | 1 | `crates/discourse-academic-tex/src/texpdf.rs:739` | - |  |
| `document_shape_is_valid_pdf` | 0 | `crates/discourse-academic-tex/src/texpdf.rs:753` | - |  |
| `empty_doc_is_an_error` | 0 | `crates/discourse-academic-tex/src/texpdf.rs:768` | - |  |
| `hostile_font_bytes_error_not_panic` | 0 | `crates/discourse-academic-tex/src/texpdf.rs:773` | - |  |
| `symbol_of` | 1 | `crates/discourse-academic-tex/src/typeset.rs:80` | - | Greek + symbol command names -> their Unicode scalar. |
| `char_class` | 1 | `crates/discourse-academic-tex/src/typeset.rs:189` | - | Class of a raw character for spacing purposes. |
| `sep` | 3 | `crates/discourse-academic-tex/src/typeset.rs:203` | - | Space (in fractions of `size`) between adjacent atoms. |
| `parse` | 1 | `crates/discourse-academic-tex/src/typeset.rs:220` | - |  |
| `parse_list` | 3 | `crates/discourse-academic-tex/src/typeset.rs:229` | - |  |
| `inner` | 4 | `crates/discourse-academic-tex/src/typeset.rs:231` | - |  |
| `parse_script` | 3 | `crates/discourse-academic-tex/src/typeset.rs:347` | - |  |
| `attach_script` | 3 | `crates/discourse-academic-tex/src/typeset.rs:365` | - |  |
| `braced` | 3 | `crates/discourse-academic-tex/src/typeset.rs:388` | - |  |
| `force_regular` | 1 | `crates/discourse-academic-tex/src/typeset.rs:409` | physics |  |
| `impl Lay<'a>::text` | 5 | `crates/discourse-academic-tex/src/typeset.rs:437` | - |  |
| `layout_atom` | 5 | `crates/discourse-academic-tex/src/typeset.rs:453` | - |  |
| `width_of` | 3 | `crates/discourse-academic-tex/src/typeset.rs:544` | - |  |
| `scripts` | 6 | `crates/discourse-academic-tex/src/typeset.rs:559` | - |  |
| `ch_w` | 4 | `crates/discourse-academic-tex/src/typeset.rs:591` | - |  |
| `math` | 3 | `crates/discourse-academic-tex/src/typeset.rs:599` | - | Typeset a math fragment to positioned items. |
| `fixed` | 3 | `crates/discourse-academic-tex/src/typeset.rs:638` | - |  |
| `plain_math_lays_out` | 0 | `crates/discourse-academic-tex/src/typeset.rs:643` | - |  |
| `scripts_and_frac` | 0 | `crates/discourse-academic-tex/src/typeset.rs:650` | - |  |
| `greek_names_resolve` | 0 | `crates/discourse-academic-tex/src/typeset.rs:659` | - |  |
| `outside_subset_falls_back` | 0 | `crates/discourse-academic-tex/src/typeset.rs:664` | - |  |
| `hostile_never_panics` | 0 | `crates/discourse-academic-tex/src/typeset.rs:671` | - |  |
