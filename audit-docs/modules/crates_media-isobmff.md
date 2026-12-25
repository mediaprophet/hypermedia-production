# `crates/media-isobmff`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_Clean-room ISO Base Media File Format (MP4, ISO/IEC 14496-12/14/15) and QuickTime (MOV) support.

- **Demux:** [`open`] parses box headers plus `moov` (and `moof` for fragmented files) from a
[`ByteSource`] and builds per-track [`Sample`] tables; media data is read on demand with
[`Mp4File::read_sample`].
- **Mux:** [`Mp4Writer`] writes progressive MP4/MOV (optionally faststart);
[`FragmentedWriter`] writes fragmented MP4.

See the crate README for supported boxes and limitations._

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl FourCc::new` | 1 | `crates/media-isobmff/src/bytes.rs:12` | - |  |
| `impl FourCc::as_u32` | 1 | `crates/media-isobmff/src/bytes.rs:15` | - |  |
| `impl FourCc::to_string_lossy` | 1 | `crates/media-isobmff/src/bytes.rs:19` | - | Lossy string form; `©` (0xA9) is mapped to U+00A9, other non-printables to `?`. |
| `impl fmt::Display for FourCc::fmt` | 2 | `crates/media-isobmff/src/bytes.rs:32` | - |  |
| `impl fmt::Debug for FourCc::fmt` | 2 | `crates/media-isobmff/src/bytes.rs:37` | - |  |
| `impl From<&[u8; 4]> for FourCc::from` | 1 | `crates/media-isobmff/src/bytes.rs:42` | - |  |
| `impl PartialEq<[u8; 4]> for FourCc::eq` | 2 | `crates/media-isobmff/src/bytes.rs:47` | - |  |
| `impl PartialEq<&[u8; 4]> for FourCc::eq` | 2 | `crates/media-isobmff/src/bytes.rs:52` | - |  |
| `impl PartialEq<&&[u8; 4]> for FourCc::eq` | 2 | `crates/media-isobmff/src/bytes.rs:57` | - |  |
| `impl Cur<'a>::new` | 2 | `crates/media-isobmff/src/bytes.rs:71` | - |  |
| `impl Cur<'a>::remaining` | 1 | `crates/media-isobmff/src/bytes.rs:74` | - |  |
| `impl Cur<'a>::rest` | 1 | `crates/media-isobmff/src/bytes.rs:77` | - |  |
| `impl Cur<'a>::bytes` | 2 | `crates/media-isobmff/src/bytes.rs:80` | - |  |
| `impl Cur<'a>::skip` | 2 | `crates/media-isobmff/src/bytes.rs:89` | - |  |
| `impl Cur<'a>::array` | 1 | `crates/media-isobmff/src/bytes.rs:92` | - |  |
| `impl Cur<'a>::u8` | 1 | `crates/media-isobmff/src/bytes.rs:98` | - |  |
| `impl Cur<'a>::u16` | 1 | `crates/media-isobmff/src/bytes.rs:101` | - |  |
| `impl Cur<'a>::i16` | 1 | `crates/media-isobmff/src/bytes.rs:104` | - |  |
| `impl Cur<'a>::u24` | 1 | `crates/media-isobmff/src/bytes.rs:107` | - |  |
| `impl Cur<'a>::u32` | 1 | `crates/media-isobmff/src/bytes.rs:111` | - |  |
| `impl Cur<'a>::i32` | 1 | `crates/media-isobmff/src/bytes.rs:114` | - |  |
| `impl Cur<'a>::u64` | 1 | `crates/media-isobmff/src/bytes.rs:117` | - |  |
| `impl Cur<'a>::i64` | 1 | `crates/media-isobmff/src/bytes.rs:120` | - |  |
| `impl Cur<'a>::f64` | 1 | `crates/media-isobmff/src/bytes.rs:123` | - |  |
| `impl Cur<'a>::fourcc` | 1 | `crates/media-isobmff/src/bytes.rs:126` | - |  |
| `impl Cur<'a>::full_header` | 1 | `crates/media-isobmff/src/bytes.rs:130` | - | Full-box header: (version, flags). |
| `impl Cur<'a>::count` | 2 | `crates/media-isobmff/src/bytes.rs:135` | - | Read a count and verify that `count * entry_size` bytes remain (allocation guard). |
| `impl Cur<'a>::check_count` | 3 | `crates/media-isobmff/src/bytes.rs:140` | - |  |
| `parse_box_header` | 1 | `crates/media-isobmff/src/bytes.rs:160` | - | Parse a box header from `buf` (needs up to 32 bytes; fewer if available). |
| `boxes` | 1 | `crates/media-isobmff/src/bytes.rs:209` | - |  |
| `impl Iterator for Boxes<'a>::next` | 1 | `crates/media-isobmff/src/bytes.rs:219` | - |  |
| `find` | 2 | `crates/media-isobmff/src/bytes.rs:264` | - | Find the first child of the given type (malformed trailing children are ignored). |
| `impl BoxBuf::new` | 0 | `crates/media-isobmff/src/bytes.rs:278` | - |  |
| `impl BoxBuf::start` | 2 | `crates/media-isobmff/src/bytes.rs:282` | - | Begin a box; returns a marker to pass to [`end`](Self::end). |
| `impl BoxBuf::start_full` | 4 | `crates/media-isobmff/src/bytes.rs:288` | - |  |
| `impl BoxBuf::end` | 2 | `crates/media-isobmff/src/bytes.rs:293` | - |  |
| `impl BoxBuf::leaf` | 3 | `crates/media-isobmff/src/bytes.rs:298` | - | Append a complete box with the given payload. |
| `impl BoxBuf::u8` | 2 | `crates/media-isobmff/src/bytes.rs:303` | - |  |
| `impl BoxBuf::u16` | 2 | `crates/media-isobmff/src/bytes.rs:306` | - |  |
| `impl BoxBuf::i16` | 2 | `crates/media-isobmff/src/bytes.rs:309` | - |  |
| `impl BoxBuf::u32` | 2 | `crates/media-isobmff/src/bytes.rs:312` | - |  |
| `impl BoxBuf::i32` | 2 | `crates/media-isobmff/src/bytes.rs:315` | - |  |
| `impl BoxBuf::u64` | 2 | `crates/media-isobmff/src/bytes.rs:318` | - |  |
| `impl BoxBuf::i64` | 2 | `crates/media-isobmff/src/bytes.rs:321` | - |  |
| `impl BoxBuf::f64` | 2 | `crates/media-isobmff/src/bytes.rs:324` | - |  |
| `impl BoxBuf::bytes` | 2 | `crates/media-isobmff/src/bytes.rs:327` | - |  |
| `impl BoxBuf::zeros` | 2 | `crates/media-isobmff/src/bytes.rs:330` | - |  |
| `impl BoxBuf::len` | 1 | `crates/media-isobmff/src/bytes.rs:333` | - |  |
| `header_forms` | 0 | `crates/media-isobmff/src/bytes.rs:343` | - |  |
| `iterate_children` | 0 | `crates/media-isobmff/src/bytes.rs:364` | - |  |
| `cursor_bounds` | 0 | `crates/media-isobmff/src/bytes.rs:381` | - |  |
| `impl MasteringDisplay::bt2020` | 2 | `crates/media-isobmff/src/codec.rs:62` | - | BT.2020 primaries, D65, with the given peak and black in cd/m². |
| `impl MasteringDisplay::max_nits` | 1 | `crates/media-isobmff/src/codec.rs:75` | - |  |
| `impl MasteringDisplay::to_bytes` | 1 | `crates/media-isobmff/src/codec.rs:79` | - | The 24-byte payload shared by `mdcv` and the SEI message. |
| `impl MasteringDisplay::parse` | 1 | `crates/media-isobmff/src/codec.rs:91` | - |  |
| `impl CodecConfig::name` | 1 | `crates/media-isobmff/src/codec.rs:229` | - | A short human-readable codec name. |
| `impl AvcConfig::new` | 3 | `crates/media-isobmff/src/codec.rs:269` | - | Build from parameter sets (NAL units without start codes); profile/level taken from the first SPS. |
| `impl AvcConfig::parse` | 1 | `crates/media-isobmff/src/codec.rs:286` | - |  |
| `impl AvcConfig::to_bytes` | 1 | `crates/media-isobmff/src/codec.rs:316` | - |  |
| `impl HevcConfig::parse` | 1 | `crates/media-isobmff/src/codec.rs:370` | - |  |
| `impl HevcConfig::to_bytes` | 1 | `crates/media-isobmff/src/codec.rs:423` | - |  |
| `impl HevcConfig::nalus_of` | 2 | `crates/media-isobmff/src/codec.rs:455` | - |  |
| `impl HevcConfig::vps` | 1 | `crates/media-isobmff/src/codec.rs:462` | - |  |
| `impl HevcConfig::sps` | 1 | `crates/media-isobmff/src/codec.rs:465` | - |  |
| `impl HevcConfig::pps` | 1 | `crates/media-isobmff/src/codec.rs:468` | - |  |
| `impl Av1Config::parse` | 1 | `crates/media-isobmff/src/codec.rs:490` | - |  |
| `impl Av1Config::to_bytes` | 1 | `crates/media-isobmff/src/codec.rs:513` | - |  |
| `impl VpcConfig::parse` | 1 | `crates/media-isobmff/src/codec.rs:548` | - |  |
| `impl VpcConfig::to_bytes` | 1 | `crates/media-isobmff/src/codec.rs:586` | - |  |
| `impl AacConfig::from_asc` | 1 | `crates/media-isobmff/src/codec.rs:624` | - | Build from an AudioSpecificConfig, decoding its header fields. |
| `impl AacConfig::channels` | 1 | `crates/media-isobmff/src/codec.rs:637` | - | Channel count implied by the channel configuration (0 if unspecified). |
| `parse_asc` | 1 | `crates/media-isobmff/src/codec.rs:647` | - | Decode (audio object type, sampling frequency, channel configuration) from an AudioSpecificConfig. |
| `impl PcmConfig::bytes_per_frame` | 1 | `crates/media-isobmff/src/codec.rs:685` | - | Bytes per interleaved audio frame (all channels). |
| `impl OpusConfig::parse` | 1 | `crates/media-isobmff/src/codec.rs:703` | - |  |
| `impl OpusConfig::to_bytes` | 1 | `crates/media-isobmff/src/codec.rs:715` | - |  |
| `impl FlacConfig::parse` | 1 | `crates/media-isobmff/src/codec.rs:740` | - |  |
| `impl TimecodeConfig::drop_frame` | 1 | `crates/media-isobmff/src/codec.rs:780` | - |  |
| `impl TimecodeConfig::format_frame` | 2 | `crates/media-isobmff/src/codec.rs:784` | - | Format a frame number as `HH:MM:SS:FF` (`;` before the frames when drop-frame). |
| `impl ApvConfig::from_record` | 1 | `crates/media-isobmff/src/codec.rs:833` | - | Build from a raw `APVDecoderConfigurationRecord` (starting with `configurationVersion = 1`). |
| `impl ApvConfig::parse` | 1 | `crates/media-isobmff/src/codec.rs:874` | - | Parse the payload of an `apvC` box (with or without the 4-byte `FullBox` header). |
| `impl ApvConfig::to_bytes` | 1 | `crates/media-isobmff/src/codec.rs:892` | - | Serialize the full `apvC` box payload (4-byte `FullBox` header + `APVDecoderConfigurationRecord`). |
| `is_video_fourcc` | 1 | `crates/media-isobmff/src/codec.rs:933` | - |  |
| `is_audio_fourcc` | 1 | `crates/media-isobmff/src/codec.rs:963` | - |  |
| `parse_sample_entry` | 4 | `crates/media-isobmff/src/codec.rs:992` | - | Parse one `stsd` entry. `handler` is the track handler type; `is_qt` selects QuickTime |
| `qt_pcm` | 2 | `crates/media-isobmff/src/codec.rs:1233` | - |  |
| `parse_btrt` | 1 | `crates/media-isobmff/src/codec.rs:1284` | - |  |
| `parse_colr` | 1 | `crates/media-isobmff/src/codec.rs:1293` | - |  |
| `descriptor` | 1 | `crates/media-isobmff/src/codec.rs:1315` | - |  |
| `parse_esds` | 1 | `crates/media-isobmff/src/codec.rs:1328` | - |  |
| `put_descriptor` | 3 | `crates/media-isobmff/src/codec.rs:1391` | - |  |
| `esds_payload` | 5 | `crates/media-isobmff/src/codec.rs:1402` | - |  |
| `impl SampleEntry::video` | 4 | `crates/media-isobmff/src/codec.rs:1432` | - | Convenience constructor for a video entry. |
| `impl SampleEntry::audio` | 5 | `crates/media-isobmff/src/codec.rs:1465` | - | Convenience constructor for an audio entry (ISO v0 layout; the muxer upgrades PCM in MOV to v2). |
| `impl SampleEntry::avc` | 3 | `crates/media-isobmff/src/codec.rs:1488` | - | H.264 entry (`avc1`). |
| `impl SampleEntry::hevc` | 3 | `crates/media-isobmff/src/codec.rs:1492` | - | HEVC entry (`hvc1`, parameter sets in the config only). |
| `impl SampleEntry::av1` | 3 | `crates/media-isobmff/src/codec.rs:1496` | - | AV1 entry (`av01`). |
| `impl SampleEntry::prores` | 3 | `crates/media-isobmff/src/codec.rs:1500` | - | ProRes entry; `fourcc` one of `apch`/`apcn`/`apcs`/`apco`/`ap4h`/`ap4x`. |
| `impl SampleEntry::dnx` | 3 | `crates/media-isobmff/src/codec.rs:1510` | - | Avid DNxHD / DNxHR entry (`AVdn`, or `AVdh` for DNxHR). |
| `impl SampleEntry::apv` | 3 | `crates/media-isobmff/src/codec.rs:1518` | - | Advanced Professional Video entry (`apv1` + `apvC`). |
| `impl SampleEntry::jpeg` | 2 | `crates/media-isobmff/src/codec.rs:1526` | - | Motion-JPEG entry (`jpeg`). |
| `impl SampleEntry::aac` | 3 | `crates/media-isobmff/src/codec.rs:1531` | - | AAC entry (`mp4a` + `esds`) from an AudioSpecificConfig. |
| `impl SampleEntry::pcm` | 1 | `crates/media-isobmff/src/codec.rs:1541` | - | PCM entry. The muxer picks the on-disk format (`sowt`/`twos`/`lpcm` for MOV, `ipcm`/`fpcm` for MP4). |
| `impl SampleEntry::write` | 3 | `crates/media-isobmff/src/codec.rs:1552` | - | Serialize as a complete sample entry box. For PCM the format is chosen from the brand. |
| `write_btrt` | 2 | `crates/media-isobmff/src/codec.rs:1811` | - |  |
| `roundtrip` | 3 | `crates/media-isobmff/src/codec.rs:1823` | - |  |
| `avcc_roundtrip` | 0 | `crates/media-isobmff/src/codec.rs:1831` | - |  |
| `hvcc_roundtrip` | 0 | `crates/media-isobmff/src/codec.rs:1870` | - |  |
| `av1_vp9_opus_roundtrip` | 0 | `crates/media-isobmff/src/codec.rs:1907` | - |  |
| `aac_esds_roundtrip` | 0 | `crates/media-isobmff/src/codec.rs:1940` | - |  |
| `quicktime_mpeg_audio_entries` | 0 | `crates/media-isobmff/src/codec.rs:1958` | - | QuickTime's `.mp2` entry (what ffmpeg writes for MP2 in MOV) is MPEG audio, as `.mp3` is, |
| `pcm_entries` | 0 | `crates/media-isobmff/src/codec.rs:1974` | - |  |
| `timecode_and_prores` | 0 | `crates/media-isobmff/src/codec.rs:1998` | - |  |
| `asc_parse` | 0 | `crates/media-isobmff/src/codec.rs:2028` | - |  |
| `impl Default for DemuxLimits::default` | 0 | `crates/media-isobmff/src/demux.rs:31` | - |  |
| `bounded_count` | 2 | `crates/media-isobmff/src/demux.rs:44` | - |  |
| `impl Track::codec` | 1 | `crates/media-isobmff/src/demux.rs:142` | - | The first sample entry's codec configuration. |
| `impl Track::video` | 1 | `crates/media-isobmff/src/demux.rs:145` | - |  |
| `impl Track::display_rotation` | 1 | `crates/media-isobmff/src/demux.rs:156` | numerics | Clockwise quarter turns (0–3) the `tkhd` matrix applies for display, or None when it is not |
| `impl Track::audio` | 1 | `crates/media-isobmff/src/demux.rs:166` | - |  |
| `impl Track::presentation_pts` | 2 | `crates/media-isobmff/src/demux.rs:170` | - | Presentation (edit-adjusted) pts of sample `i`. |
| `impl Track::sample_at_pts` | 2 | `crates/media-isobmff/src/demux.rs:177` | - | Index of the sample being presented at raw media time `pts` (the last sample, in |
| `impl Track::sample_at_presentation_time` | 2 | `crates/media-isobmff/src/demux.rs:187` | - | Like [`sample_at_pts`](Self::sample_at_pts) but for edit-adjusted presentation time. |
| `impl Track::sync_sample_before` | 2 | `crates/media-isobmff/src/demux.rs:191` | - | The closest sync sample at or before `index` (decode order); 0 if there is none. |
| `impl Track::sync_samples` | 1 | `crates/media-isobmff/src/demux.rs:200` | - | Indices of all sync samples. |
| `impl Track::finish_indexes` | 1 | `crates/media-isobmff/src/demux.rs:204` | - |  |
| `impl Metadata::get` | 2 | `crates/media-isobmff/src/demux.rs:225` | - |  |
| `impl Metadata::title` | 1 | `crates/media-isobmff/src/demux.rs:232` | - | Title from `©nam` or the `com.apple.quicktime.title` key. |
| `impl Mp4File::read_sample` | 4 | `crates/media-isobmff/src/demux.rs:263` | - | Read the bytes of sample `index` of track `track` (index into [`tracks`](Self::tracks)). |
| `impl Mp4File::sample_at_pts` | 3 | `crates/media-isobmff/src/demux.rs:273` | - |  |
| `impl Mp4File::sync_sample_before` | 3 | `crates/media-isobmff/src/demux.rs:276` | - |  |
| `impl Mp4File::track_of_kind` | 2 | `crates/media-isobmff/src/demux.rs:280` | - | First track of the given kind. |
| `read_range` | 3 | `crates/media-isobmff/src/demux.rs:285` | - |  |
| `open` | 1 | `crates/media-isobmff/src/demux.rs:296` | - | Parse an MP4/MOV file. Only box headers, `ftyp`, `moov` and `moof` boxes are read. |
| `open_with_limits` | 2 | `crates/media-isobmff/src/demux.rs:300` | - |  |
| `parse_language` | 1 | `crates/media-isobmff/src/demux.rs:483` | - |  |
| `rescale` | 3 | `crates/media-isobmff/src/demux.rs:501` | - |  |
| `parse_trak` | 4 | `crates/media-isobmff/src/demux.rs:508` | - |  |
| `validate_self_contained_data` | 1 | `crates/media-isobmff/src/demux.rs:681` | - | Narrow local-file profile; no external URLs, aliases, extra entries or duplicate tables. |
| `impl SttsCursor<'_>::take` | 2 | `crates/media-isobmff/src/demux.rs:729` | - | Advance by `n` samples, returning the summed duration. |
| `impl SttsCursor<'_>::next_value` | 1 | `crates/media-isobmff/src/demux.rs:745` | - |  |
| `parse_stbl` | 5 | `crates/media-isobmff/src/demux.rs:757` | - |  |
| `parse_moof` | 7 | `crates/media-isobmff/src/demux.rs:1048` | - |  |
| `parse_udta` | 2 | `crates/media-isobmff/src/demux.rs:1173` | - |  |
| `parse_meta` | 2 | `crates/media-isobmff/src/demux.rs:1189` | - |  |
| `language_codes` | 0 | `crates/media-isobmff/src/demux.rs:1239` | - |  |
| `stts_cursor` | 0 | `crates/media-isobmff/src/demux.rs:1247` | - |  |
| `rejects_no_moov_and_cmov` | 0 | `crates/media-isobmff/src/demux.rs:1261` | - |  |
| `metadata_qt_and_ilst` | 0 | `crates/media-isobmff/src/demux.rs:1272` | - |  |
| `full` | 4 | `crates/media-isobmff/src/demux.rs:1299` | - |  |
| `handmade` | 1 | `crates/media-isobmff/src/demux.rs:1307` | - | Hand-built file: uuid/wide/skip boxes, stz2 sizes, co64, ctts v1 with negative offsets, |
| `handmade_sample_table` | 0 | `crates/media-isobmff/src/demux.rs:1448` | - |  |
| `absurd_counts_are_bounded` | 0 | `crates/media-isobmff/src/demux.rs:1489` | - |  |
| `caller_limits_refuse_input_track_and_table_counts_before_expansion` | 0 | `crates/media-isobmff/src/demux.rs:1507` | - |  |
| `invalid` | 1 | `crates/media-isobmff/src/error.rs:36` | - |  |
| `impl WriterOptions::new` | 1 | `crates/media-isobmff/src/mux.rs:29` | - |  |
| `impl TrackConfig::new` | 2 | `crates/media-isobmff/src/mux.rs:56` | - |  |
| `handler_of` | 1 | `crates/media-isobmff/src/mux.rs:87` | - |  |
| `impl Tables::new` | 0 | `crates/media-isobmff/src/mux.rs:120` | - |  |
| `impl Tables::push_run` | 3 | `crates/media-isobmff/src/mux.rs:126` | - |  |
| `pack_language` | 1 | `crates/media-isobmff/src/mux.rs:150` | - |  |
| `rescale` | 3 | `crates/media-isobmff/src/mux.rs:159` | - |  |
| `write_ftyp` | 2 | `crates/media-isobmff/src/mux.rs:168` | - |  |
| `movie_duration` | 2 | `crates/media-isobmff/src/mux.rs:187` | - |  |
| `effective_edits` | 2 | `crates/media-isobmff/src/mux.rs:195` | - |  |
| `presentation_duration` | 2 | `crates/media-isobmff/src/mux.rs:215` | - |  |
| `write_mvhd` | 4 | `crates/media-isobmff/src/mux.rs:224` | - |  |
| `write_trak` | 6 | `crates/media-isobmff/src/mux.rs:249` | physics |  |
| `write_udta` | 2 | `crates/media-isobmff/src/mux.rs:514` | - |  |
| `validate_track` | 1 | `crates/media-isobmff/src/mux.rs:540` | - |  |
| `impl Mp4Writer<W>::new` | 2 | `crates/media-isobmff/src/mux.rs:573` | - | Start a file: writes `ftyp`, a placeholder box and the `mdat` header. |
| `impl Mp4Writer<W>::add_track` | 2 | `crates/media-isobmff/src/mux.rs:602` | - | Add a track; returns its index (track ids are index + 1). |
| `impl Mp4Writer<W>::add_timecode_track` | 4 | `crates/media-isobmff/src/mux.rs:621` | - | Add a QuickTime timecode track referenced by `video_track`. Its single sample (the start |
| `impl Mp4Writer<W>::write_sample` | 3 | `crates/media-isobmff/src/mux.rs:652` | - | Append one sample to track `track` (decode order). For PCM tracks `data` may hold any whole |
| `impl Mp4Writer<W>::finish_mdat` | 1 | `crates/media-isobmff/src/mux.rs:720` | - |  |
| `impl Mp4Writer<W>::build_moov` | 3 | `crates/media-isobmff/src/mux.rs:766` | physics |  |
| `impl Mp4Writer<W>::finish` | 1 | `crates/media-isobmff/src/mux.rs:786` | - | Finish the file with `moov` after `mdat`. Returns the underlying writer. |
| `impl Mp4Writer<W>::finish_faststart` | 1 | `crates/media-isobmff/src/mux.rs:797` | - | Finish with `moov` in front of `mdat` ("fast start"): media data is shifted forward in place. |
| `impl FragmentedWriter<W>::new` | 2 | `crates/media-isobmff/src/mux.rs:849` | - |  |
| `impl FragmentedWriter<W>::add_track` | 2 | `crates/media-isobmff/src/mux.rs:862` | - | Add a track (before the first fragment). PCM is not supported in fragments. |
| `impl FragmentedWriter<W>::write_init` | 1 | `crates/media-isobmff/src/mux.rs:888` | - |  |
| `impl FragmentedWriter<W>::write_sample` | 3 | `crates/media-isobmff/src/mux.rs:917` | - | Buffer a sample for the next fragment. |
| `impl FragmentedWriter<W>::build_moof` | 2 | `crates/media-isobmff/src/mux.rs:929` | - |  |
| `impl FragmentedWriter<W>::flush_fragment` | 1 | `crates/media-isobmff/src/mux.rs:965` | - | Write all buffered samples as one `moof` + `mdat` fragment (no-op if nothing is buffered). |
| `impl FragmentedWriter<W>::finish` | 1 | `crates/media-isobmff/src/mux.rs:1008` | - | Flush remaining samples and return the writer. |
| `avc_entry` | 0 | `crates/media-isobmff/src/mux.rs:1021` | - |  |
| `language_pack` | 0 | `crates/media-isobmff/src/mux.rs:1030` | - |  |
| `simple_roundtrip_and_faststart` | 0 | `crates/media-isobmff/src/mux.rs:1037` | - |  |
| `fragmented_roundtrip` | 0 | `crates/media-isobmff/src/mux.rs:1109` | - |  |
| `trait ByteSource::len` | 1 | `crates/media-isobmff/src/source.rs:11` | - | Total length in bytes. |
| `trait ByteSource::read_at` | 3 | `crates/media-isobmff/src/source.rs:13` | - | Fill `buf` entirely with bytes starting at `offset`; fail with `UnexpectedEof` if past the end. |
| `trait ByteSource::is_empty` | 1 | `crates/media-isobmff/src/source.rs:15` | - | True if the source holds no bytes. |
| `eof` | 0 | `crates/media-isobmff/src/source.rs:20` | - |  |
| `impl ByteSource for [u8]::len` | 1 | `crates/media-isobmff/src/source.rs:25` | - |  |
| `impl ByteSource for [u8]::read_at` | 3 | `crates/media-isobmff/src/source.rs:28` | - |  |
| `impl ByteSource for Vec<u8>::len` | 1 | `crates/media-isobmff/src/source.rs:38` | - |  |
| `impl ByteSource for Vec<u8>::read_at` | 3 | `crates/media-isobmff/src/source.rs:41` | - |  |
| `impl ByteSource for &T::len` | 1 | `crates/media-isobmff/src/source.rs:47` | - |  |
| `impl ByteSource for &T::read_at` | 3 | `crates/media-isobmff/src/source.rs:50` | - |  |
| `impl ByteSource for Arc<T>::len` | 1 | `crates/media-isobmff/src/source.rs:56` | - |  |
| `impl ByteSource for Arc<T>::read_at` | 3 | `crates/media-isobmff/src/source.rs:59` | - |  |
| `impl ByteSource for Box<T>::len` | 1 | `crates/media-isobmff/src/source.rs:65` | - |  |
| `impl ByteSource for Box<T>::read_at` | 3 | `crates/media-isobmff/src/source.rs:68` | - |  |
| `impl ByteSource for std::fs::File::len` | 1 | `crates/media-isobmff/src/source.rs:75` | - |  |
| `impl ByteSource for std::fs::File::read_at` | 3 | `crates/media-isobmff/src/source.rs:79` | - |  |
| `impl ByteSource for std::fs::File::read_at` | 3 | `crates/media-isobmff/src/source.rs:83` | - |  |
| `impl ByteSource for std::fs::File::read_at` | 3 | `crates/media-isobmff/src/source.rs:96` | - |  |
| `slice_reads` | 0 | `crates/media-isobmff/src/source.rs:109` | - |  |
| `tool` | 1 | `crates/media-isobmff/tests/common/mod.rs:10` | - | Find a tool silently (see `media_test_support::oracle`). |
| `ffmpeg` | 0 | `crates/media-isobmff/tests/common/mod.rs:19` | - | ffmpeg, or `None` after printing `SKIPPED` (a failure with `FILMCRAFT_REQUIRE_ORACLES=1`). |
| `ffprobe` | 0 | `crates/media-isobmff/tests/common/mod.rs:24` | - | ffprobe, or `None` after printing `SKIPPED` (a failure with `FILMCRAFT_REQUIRE_ORACLES=1`). |
| `fixture_dir` | 0 | `crates/media-isobmff/tests/common/mod.rs:28` | - |  |
| `out_dir` | 0 | `crates/media-isobmff/tests/common/mod.rs:32` | - |  |
| `fixture_specs` | 0 | `crates/media-isobmff/tests/common/mod.rs:42` | - | (fixture name, ffmpeg arguments after the global options, output file name derived from the name). |
| `run_ffmpeg` | 3 | `crates/media-isobmff/tests/common/mod.rs:335` | - |  |
| `fixture` | 1 | `crates/media-isobmff/tests/common/mod.rs:359` | - | Path to a fixture, generating it with ffmpeg if needed. `None` if ffmpeg is missing or the |
| `all_fixture_names` | 0 | `crates/media-isobmff/tests/common/mod.rs:374` | - |  |
| `probe_json` | 2 | `crates/media-isobmff/tests/common/mod.rs:380` | - |  |
| `packets` | 1 | `crates/media-isobmff/tests/common/mod.rs:394` | - |  |
| `streams` | 1 | `crates/media-isobmff/tests/common/mod.rs:400` | - |  |
| `int` | 1 | `crates/media-isobmff/tests/common/mod.rs:406` | - |  |
| `ffmpeg_decode_errors` | 1 | `crates/media-isobmff/tests/common/mod.rs:415` | - | Decode a file with ffmpeg to the null muxer; returns stderr (empty on success). |
| `impl Rng::next` | 1 | `crates/media-isobmff/tests/fuzz.rs:10` | - |  |
| `impl Rng::below` | 2 | `crates/media-isobmff/tests/fuzz.rs:17` | - |  |
| `synthetic_files` | 0 | `crates/media-isobmff/tests/fuzz.rs:22` | - |  |
| `exercise` | 1 | `crates/media-isobmff/tests/fuzz.rs:119` | - |  |
| `mutate_all` | 3 | `crates/media-isobmff/tests/fuzz.rs:141` | - |  |
| `mutated_synthetic_files_never_panic` | 0 | `crates/media-isobmff/tests/fuzz.rs:204` | - |  |
| `mutated_ffmpeg_fixtures_never_panic` | 0 | `crates/media-isobmff/tests/fuzz.rs:212` | - |  |
| `truncations_never_panic` | 0 | `crates/media-isobmff/tests/fuzz.rs:234` | - |  |
| `pcm_name_matches` | 2 | `crates/media-isobmff/tests/oracle_demux.rs:9` | - |  |
| `check_stream` | 3 | `crates/media-isobmff/tests/oracle_demux.rs:35` | - |  |
| `gcd` | 2 | `crates/media-isobmff/tests/oracle_demux.rs:134` | - |  |
| `check_packets` | 4 | `crates/media-isobmff/tests/oracle_demux.rs:140` | - | `strict`: ffprobe timestamps must equal ours + edit offset. Otherwise (edit starting mid-frame, |
| `check_fixture` | 1 | `crates/media-isobmff/tests/oracle_demux.rs:196` | - |  |
| `specific_properties` | 0 | `crates/media-isobmff/tests/oracle_demux.rs:272` | - |  |
| `generate_fixtures` | 0 | `crates/media-isobmff/tests/oracle_demux.rs:313` | - | Pre-generate every fixture (`cargo xtask fixtures`). |
| `interleave` | 2 | `crates/media-isobmff/tests/oracle_mux.rs:12` | - | All samples of all tracks in decode order interleaved by decode time: (track, sample index). |
| `track_config` | 3 | `crates/media-isobmff/tests/oracle_mux.rs:27` | - |  |
| `remux` | 5 | `crates/media-isobmff/tests/oracle_mux.rs:42` | - |  |
| `stream_packets` | 1 | `crates/media-isobmff/tests/oracle_mux.rs:117` | - |  |
| `assert_same_packets` | 2 | `crates/media-isobmff/tests/oracle_mux.rs:136` | - | Compare ffprobe's view of two files (per-stream packets: pts, dts, size, key flag). |
| `assert_same_streams` | 2 | `crates/media-isobmff/tests/oracle_mux.rs:163` | - |  |
| `decode_clean` | 1 | `crates/media-isobmff/tests/oracle_mux.rs:187` | - |  |
| `remux_h264_aac_mp4_variants` | 0 | `crates/media-isobmff/tests/oracle_mux.rs:197` | - |  |
| `remux_other_codecs` | 0 | `crates/media-isobmff/tests/oracle_mux.rs:220` | - |  |
| `remux_prores_pcm24_with_timecode` | 0 | `crates/media-isobmff/tests/oracle_mux.rs:254` | - |  |
| `pcm_in_mp4_ipcm` | 0 | `crates/media-isobmff/tests/oracle_mux.rs:303` | - |  |
| `aac_priming_edit` | 0 | `crates/media-isobmff/tests/oracle_mux.rs:315` | - |  |
| `fragmented_writer_ffmpeg` | 0 | `crates/media-isobmff/tests/oracle_mux.rs:351` | - |  |
| `sample_strategy` | 0 | `crates/media-isobmff/tests/roundtrip.rs:15` | - |  |
| `payload` | 3 | `crates/media-isobmff/tests/roundtrip.rs:26` | - |  |
| `entry` | 1 | `crates/media-isobmff/tests/roundtrip.rs:30` | - |  |
| `sample_lookup` | 0 | `crates/media-isobmff/tests/roundtrip.rs:158` | - |  |
| `large_offsets_use_co64_and_largesize_mdat` | 0 | `crates/media-isobmff/tests/roundtrip.rs:191` | - |  |
| `all_empty_samples_roundtrip` | 0 | `crates/media-isobmff/tests/roundtrip.rs:244` | - | Found by `progressive_roundtrip`: only zero-byte samples must not be written as uniform |
