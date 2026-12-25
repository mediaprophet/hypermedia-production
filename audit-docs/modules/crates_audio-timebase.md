# `crates/audio-timebase`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Audio timebase, synchronization, metric and SMPTE conversions.

Provides deterministic conversions between musical time (bars, beats, ticks at PPQ = 960),
real elapsed seconds, raw sample indices across sample rates (8 kHz to 768 kHz),
drop-frame and non-drop-frame SMPTE timecodes, 35mm film Feet+Frames, and dynamic tempo maps.

Grounded in international human rights instruments (UDHR Articles 19, 27; ICESCR Article 15)
and Informatics Fiduciary duties ensuring lossless temporal synchronization and moral attribution._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl NoteValue::ticks` | 1 | `crates/audio-timebase/src/grid.rs:31` | - | Ticks in a straight note of this value in 4/4. |
| `impl NoteValue::label` | 1 | `crates/audio-timebase/src/grid.rs:43` | - |  |
| `impl Default for GridDivision::default` | 0 | `crates/audio-timebase/src/grid.rs:77` | - |  |
| `impl GridDivision::label` | 1 | `crates/audio-timebase/src/grid.rs:87` | - |  |
| `impl GridDivision::note_ticks` | 5 | `crates/audio-timebase/src/grid.rs:109` | - |  |
| `impl GridDivision::step_samples` | 5 | `crates/audio-timebase/src/grid.rs:132` | - | Step size in samples at position `at`. |
| `impl GridDivision::snap` | 5 | `crates/audio-timebase/src/grid.rs:158` | - | Snap `pos` to the nearest grid line. |
| `impl GridDivision::line_at_or_before` | 5 | `crates/audio-timebase/src/grid.rs:171` | - | The grid line at or immediately before `pos`. |
| `impl GridDivision::next_line` | 5 | `crates/audio-timebase/src/grid.rs:199` | - | The first grid line strictly after `line`. |
| `impl GridDivision::lines` | 7 | `crates/audio-timebase/src/grid.rs:216` | - | List all grid lines within `[start, end)`, capped at `max` entries. |
| `sixteenth_grid_at_120` | 0 | `crates/audio-timebase/src/grid.rs:246` | - |  |
| `absolute_grids` | 0 | `crates/audio-timebase/src/grid.rs:263` | - |  |
| `lines_are_capped` | 0 | `crates/audio-timebase/src/grid.rs:281` | - |  |
| `triplets_and_dots` | 0 | `crates/audio-timebase/src/grid.rs:296` | - |  |
| `full_pipeline_round_trip` | 0 | `crates/audio-timebase/src/lib.rs:54` | - |  |
| `grid_snapping_consistency` | 0 | `crates/audio-timebase/src/lib.rs:77` | - |  |
| `to_samples` | 1 | `crates/audio-timebase/src/rate.rs:18` | - | Round a float sample count to `i64`, mapping NaN to 0 and saturating infinities. |
| `impl SampleRate::new` | 1 | `crates/audio-timebase/src/rate.rs:48` | - |  |
| `impl SampleRate::hz` | 1 | `crates/audio-timebase/src/rate.rs:56` | - |  |
| `impl SampleRate::as_f64` | 1 | `crates/audio-timebase/src/rate.rs:60` | - |  |
| `impl SampleRate::seconds` | 2 | `crates/audio-timebase/src/rate.rs:65` | - | Convert samples to real seconds. |
| `impl SampleRate::samples` | 2 | `crates/audio-timebase/src/rate.rs:70` | - | Convert real seconds to samples, rounded to nearest and saturated. |
| `impl Default for SampleRate::default` | 0 | `crates/audio-timebase/src/rate.rs:76` | - |  |
| `impl SampleRange::new` | 2 | `crates/audio-timebase/src/rate.rs:91` | - |  |
| `impl SampleRange::point` | 1 | `crates/audio-timebase/src/rate.rs:98` | - |  |
| `impl SampleRange::len` | 1 | `crates/audio-timebase/src/rate.rs:101` | - |  |
| `impl SampleRange::is_empty` | 1 | `crates/audio-timebase/src/rate.rs:104` | - |  |
| `impl SampleRange::contains` | 2 | `crates/audio-timebase/src/rate.rs:107` | - |  |
| `impl SampleRange::overlaps` | 2 | `crates/audio-timebase/src/rate.rs:110` | - |  |
| `impl SampleRange::intersect` | 2 | `crates/audio-timebase/src/rate.rs:113` | - |  |
| `impl SampleRange::shifted` | 2 | `crates/audio-timebase/src/rate.rs:118` | - |  |
| `sample_rate_bounds` | 0 | `crates/audio-timebase/src/rate.rs:131` | - |  |
| `seconds_round_trip` | 0 | `crates/audio-timebase/src/rate.rs:138` | - |  |
| `to_samples_is_total` | 0 | `crates/audio-timebase/src/rate.rs:145` | - |  |
| `range_ops` | 0 | `crates/audio-timebase/src/rate.rs:152` | - |  |
| `impl TimeSig::new` | 2 | `crates/audio-timebase/src/tempo.rs:30` | - |  |
| `impl TimeSig::ticks_per_beat` | 1 | `crates/audio-timebase/src/tempo.rs:38` | - | Number of ticks in one beat under this meter. |
| `impl TimeSig::ticks_per_bar` | 1 | `crates/audio-timebase/src/tempo.rs:44` | - | Number of ticks in a complete bar under this meter. |
| `impl Default for TimeSig::default` | 0 | `crates/audio-timebase/src/tempo.rs:51` | - |  |
| `impl MeterPoint::new` | 3 | `crates/audio-timebase/src/tempo.rs:77` | - |  |
| `impl MeterPoint::numerator` | 1 | `crates/audio-timebase/src/tempo.rs:84` | - |  |
| `impl MeterPoint::denominator` | 1 | `crates/audio-timebase/src/tempo.rs:88` | - |  |
| `impl MeterPoint::ticks_per_beat` | 1 | `crates/audio-timebase/src/tempo.rs:92` | - |  |
| `impl MeterPoint::ticks_per_bar` | 1 | `crates/audio-timebase/src/tempo.rs:96` | - |  |
| `impl BarBeat::new` | 3 | `crates/audio-timebase/src/tempo.rs:110` | - |  |
| `impl Default for TempoMap::default` | 0 | `crates/audio-timebase/src/tempo.rs:123` | - |  |
| `valid_bpm` | 1 | `crates/audio-timebase/src/tempo.rs:137` | - |  |
| `impl TempoMap::new` | 3 | `crates/audio-timebase/src/tempo.rs:146` | - |  |
| `impl TempoMap::tempos` | 1 | `crates/audio-timebase/src/tempo.rs:153` | - |  |
| `impl TempoMap::meters` | 1 | `crates/audio-timebase/src/tempo.rs:157` | - |  |
| `impl TempoMap::set_tempo` | 3 | `crates/audio-timebase/src/tempo.rs:162` | - | Insert or update the tempo at `tick`. |
| `impl TempoMap::remove_tempo` | 2 | `crates/audio-timebase/src/tempo.rs:177` | - | Remove a tempo event (the initial event at tick 0 is pinned). |
| `impl TempoMap::set_meter` | 4 | `crates/audio-timebase/src/tempo.rs:187` | - | Insert or update the meter at `tick` (snapped to the bar line at or before it). |
| `impl TempoMap::remove_meter` | 2 | `crates/audio-timebase/src/tempo.rs:214` | - | Remove a meter event (the initial event at tick 0 is pinned). |
| `impl TempoMap::tempo_at_tick` | 2 | `crates/audio-timebase/src/tempo.rs:224` | - | Active tempo at `tick`. |
| `impl TempoMap::meter_at_tick` | 2 | `crates/audio-timebase/src/tempo.rs:237` | - | Active meter at `tick`. |
| `impl TempoMap::samples_per_tick` | 2 | `crates/audio-timebase/src/tempo.rs:252` | - |  |
| `impl TempoMap::tick_to_samples` | 3 | `crates/audio-timebase/src/tempo.rs:257` | - | Convert ticks to samples. |
| `impl TempoMap::tick_to_samples_f` | 3 | `crates/audio-timebase/src/tempo.rs:261` | - |  |
| `impl TempoMap::samples_to_ticks_f` | 3 | `crates/audio-timebase/src/tempo.rs:277` | - | Convert samples to fractional ticks. |
| `impl TempoMap::samples_to_ticks` | 3 | `crates/audio-timebase/src/tempo.rs:295` | - | Convert samples to integer ticks. |
| `impl TempoMap::bar_start_tick` | 2 | `crates/audio-timebase/src/tempo.rs:300` | - | Starting tick of 1-based `bar`. |
| `impl TempoMap::bar_beat_at_tick` | 2 | `crates/audio-timebase/src/tempo.rs:323` | - | Musical `BarBeat` position at `tick`. |
| `impl TempoMap::tick_at_bar_beat` | 2 | `crates/audio-timebase/src/tempo.rs:366` | - | Musical `BarBeat` to absolute `tick`. |
| `impl TempoMap::bar_beat_at` | 3 | `crates/audio-timebase/src/tempo.rs:375` | - | Musical `BarBeat` at sample index `s`. |
| `impl TempoMap::samples_at_bar_beat` | 3 | `crates/audio-timebase/src/tempo.rs:380` | - | Sample index at musical `BarBeat`. |
| `impl TempoMap::scale_tempos` | 2 | `crates/audio-timebase/src/tempo.rs:385` | - | Scale all tempos by a constant ratio. |
| `default_map_is_120_4_4` | 0 | `crates/audio-timebase/src/tempo.rs:400` | - |  |
| `tempo_change_is_integrated` | 0 | `crates/audio-timebase/src/tempo.rs:433` | - |  |
| `meter_change_counts_bars` | 0 | `crates/audio-timebase/src/tempo.rs:448` | - |  |
| `eighth_note_meters` | 0 | `crates/audio-timebase/src/tempo.rs:477` | - |  |
| `rejects_bad_values` | 0 | `crates/audio-timebase/src/tempo.rs:498` | - |  |
| `negative_positions` | 0 | `crates/audio-timebase/src/tempo.rs:508` | - |  |
| `impl TimecodeRate::rational` | 1 | `crates/audio-timebase/src/timecode.rs:52` | - | Exact rational frame rate (numerator, denominator). |
| `impl TimecodeRate::nominal` | 1 | `crates/audio-timebase/src/timecode.rs:71` | - | Nominal frames per second integer base. |
| `impl TimecodeRate::is_drop` | 1 | `crates/audio-timebase/src/timecode.rs:77` | - | Whether this is a drop-frame SMPTE timecode rate. |
| `impl TimecodeRate::label` | 1 | `crates/audio-timebase/src/timecode.rs:85` | - | Short human-readable display label. |
| `impl TimecodeRate::frames_at` | 3 | `crates/audio-timebase/src/timecode.rs:106` | - | Total whole frames at a sample position (floored). |
| `impl TimecodeRate::samples_at_frame` | 3 | `crates/audio-timebase/src/timecode.rs:117` | - | Sample position at the beginning of frame `f`. |
| `impl TimecodeRate::samples_per_frame` | 2 | `crates/audio-timebase/src/timecode.rs:128` | - | Samples per frame (fractional). |
| `impl Timecode::new` | 5 | `crates/audio-timebase/src/timecode.rs:145` | - |  |
| `impl Timecode::from_frames` | 2 | `crates/audio-timebase/src/timecode.rs:156` | - | Compute timecode label for an absolute frame count. |
| `impl Timecode::to_frames` | 2 | `crates/audio-timebase/src/timecode.rs:185` | - | Absolute frame count corresponding to this timecode label. |
| `impl Timecode::from_samples` | 3 | `crates/audio-timebase/src/timecode.rs:197` | - | Derive timecode label from sample position. |
| `impl Timecode::to_samples` | 3 | `crates/audio-timebase/src/timecode.rs:202` | - | Sample index at the start of this timecode. |
| `impl Timecode::format` | 2 | `crates/audio-timebase/src/timecode.rs:207` | - | Format as standard `HH:MM:SS:FF` or drop-frame `HH:MM:SS;FF`. |
| `impl Timecode::parse` | 1 | `crates/audio-timebase/src/timecode.rs:217` | - | Parse timecode string (`HH:MM:SS:FF`, with `:` / `;` / `.` separators). |
| `impl FeetFrames::new` | 2 | `crates/audio-timebase/src/timecode.rs:263` | - |  |
| `impl FeetFrames::from_samples` | 3 | `crates/audio-timebase/src/timecode.rs:268` | - | Derive FeetFrames from raw audio samples. |
| `impl FeetFrames::to_total_frames` | 1 | `crates/audio-timebase/src/timecode.rs:277` | - | Total frames represented by this FeetFrames value. |
| `impl FeetFrames::to_samples` | 3 | `crates/audio-timebase/src/timecode.rs:284` | - | Convert FeetFrames to audio samples. |
| `impl FeetFrames::format` | 1 | `crates/audio-timebase/src/timecode.rs:289` | - | Format as standard `FEET+FRAMES` (e.g. `1+08`). |
| `impl FeetFrames::parse` | 1 | `crates/audio-timebase/src/timecode.rs:294` | - | Parse `FEET+FRAMES` format string. |
| `feet_frames` | 3 | `crates/audio-timebase/src/timecode.rs:312` | - | Compatibility function returning raw `(feet, frames)` tuple for 35mm film. |
| `non_drop_round_trip` | 0 | `crates/audio-timebase/src/timecode.rs:322` | - |  |
| `drop_frame_labels` | 0 | `crates/audio-timebase/src/timecode.rs:330` | - |  |
| `parse_variants` | 0 | `crates/audio-timebase/src/timecode.rs:341` | - |  |
| `feet_and_frames` | 0 | `crates/audio-timebase/src/timecode.rs:351` | - |  |
| `impl TimeFormat::label` | 1 | `crates/audio-timebase/src/transport.rs:30` | - |  |
| `impl TimeFormat::id` | 1 | `crates/audio-timebase/src/transport.rs:40` | - |  |
| `impl TimeFormat::from_id` | 1 | `crates/audio-timebase/src/transport.rs:50` | - |  |
| `impl TransportPosition::from_samples` | 5 | `crates/audio-timebase/src/transport.rs:70` | - | Calculate all multi-timebase coordinates from raw audio samples. |
| `impl TransportPosition::format` | 3 | `crates/audio-timebase/src/transport.rs:88` | - | Format this position according to the specified `TimeFormat`. |
| `min_secs` | 2 | `crates/audio-timebase/src/transport.rs:111` | - |  |
| `format_position` | 6 | `crates/audio-timebase/src/transport.rs:121` | - | Format an absolute sample position into a string. |
| `format_length` | 6 | `crates/audio-timebase/src/transport.rs:147` | - | Format a duration or length starting at `start`. |
| `parse_position` | 6 | `crates/audio-timebase/src/transport.rs:175` | - | Parse a user-entered position string into samples. |
| `ctx` | 0 | `crates/audio-timebase/src/transport.rs:233` | - |  |
| `format_min_secs` | 0 | `crates/audio-timebase/src/transport.rs:242` | - |  |
| `transport_position_snapshot` | 0 | `crates/audio-timebase/src/transport.rs:255` | - |  |
| `parse_various_formats` | 0 | `crates/audio-timebase/src/transport.rs:264` | - |  |
