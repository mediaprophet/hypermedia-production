//! Wave 4B Fiduciary Ledger, Office Codecs, Surface Layered Codecs & Geospatial Telemetry (#480–#483):
//! - #480 `qualia.cooperative.consolidate_fiduciary_revrec_and_depreciation`
//! - #481 `hypermedia.discourse.transcode_office_html_markdown_rtf_xlsx`
//! - #482 `hypermedia.surface.import_xcf_openraster_and_affinity`
//! - #483 `hypermedia.locus.ingest_adsb_ais_filegdb_mif_and_mvt`
//!
//! Copyright (c) 2026 Timothy Charles Holborn. CC BY-NC-ND 4.0.

use super::{
    opt_i64, opt_str, opt_usize, rec, resolve_optional_bytes, sha256_hex, store_encoded, store_rgba,
};
use crate::{Args, AssetHost};
use std::collections::BTreeMap;
use vibe::Value;

impl AssetHost<'_> {
    /// #480 `qualia.cooperative.consolidate_fiduciary_revrec_and_depreciation`
    pub(crate) fn consolidate_fiduciary_revrec_and_depreciation(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "contract_total_cents",
                "recognition_months",
                "as_of_date",
                "asset_cost_cents",
                "residual_cents",
                "asset_life_months",
                "depreciation_method",
                "group_currency",
                "fx_rate_e8",
                "intercompany_elim_cents",
            ],
        )?;
        let contract_total = opt_i64(a, "contract_total_cents", 120_000, 100, 10_000_000_000)?;
        let months = opt_usize(a, "recognition_months", 12, 1, 120)?;
        let as_of_date = opt_str(a, "as_of_date", "2026-06-30")?;
        let asset_cost = opt_i64(a, "asset_cost_cents", 240_000, 100, 10_000_000_000)?;
        let residual = opt_i64(a, "residual_cents", 24_000, 0, asset_cost)?;
        let life_months = opt_usize(a, "asset_life_months", 36, 1, 600)?;
        let method_name = opt_str(a, "depreciation_method", "straight_line")?;
        let group_currency = opt_str(a, "group_currency", "AUD")?;
        let fx_rate_e8 = opt_i64(a, "fx_rate_e8", 150_000_000, 1_000_000, 10_000_000_000)?;
        let interco_cents = opt_i64(a, "intercompany_elim_cents", 15_000, 0, 1_000_000_000)?;

        self.charge(256 + months + life_months, 0)?;

        use chronicle_fiduciary_ledger::{
            AccountClass, ChartOfAccounts, DepreciationMethod, EntityTrialBalance, JournalLedger,
            RevenueSchedule, consolidate_entities, fmt_money, generate_depreciation_schedule,
        };

        let dep_method = match method_name {
            "straight_line" => DepreciationMethod::StraightLine,
            "diminishing_150" => DepreciationMethod::Diminishing150,
            "diminishing_200" => DepreciationMethod::Diminishing200,
            other => {
                return Err(format!(
                    "unknown depreciation_method '{other}'; expected straight_line|diminishing_150|diminishing_200"
                ));
            }
        };

        // 1. ASC 606 / IFRS 15 Revenue Recognition Schedule
        let mut chart = ChartOfAccounts::standard_template();
        let def_acct = chart.add_account(
            "2400",
            "Deferred Cooperative Revenue",
            AccountClass::Liability,
            Some(group_currency.to_string()),
        );
        let rev_acct = chart.add_account(
            "4100",
            "Recognized Cooperative Revenue",
            AccountClass::Revenue,
            Some(group_currency.to_string()),
        );
        let mut ledger = JournalLedger::new(chart);
        let mut schedule = RevenueSchedule::new(
            1,
            "ASC606-COOP-001",
            def_acct,
            rev_acct,
            2026,
            1,
            months,
            contract_total,
        )?;
        let posted_count = schedule.post_due_entries(as_of_date, &mut ledger)?;
        let remaining_unrecognized = schedule.remaining_unrecognized();
        let schedule_sum: i64 = schedule.entries.iter().map(|e| e.amount).sum();
        let (tb_debit, tb_credit) = ledger.trial_balance_totals();

        // 2. Salvage-guarded Fixed Asset Depreciation Schedule
        let dep = generate_depreciation_schedule(
            "Cooperative Studio Workstation",
            asset_cost,
            residual,
            dep_method,
            life_months,
            2026,
            1,
        );
        let total_depreciation: i64 = dep.schedule.iter().map(|m| m.depreciation).sum();
        let final_book_value = dep
            .schedule
            .last()
            .map(|m| m.book_value)
            .unwrap_or(asset_cost);

        // 3. Multi-entity Currency Translation & Intercompany Elimination
        let mut ent_a = BTreeMap::new();
        ent_a.insert(
            "4100".to_string(),
            (
                "Member Licensing Revenue".to_string(),
                AccountClass::Revenue,
                contract_total - remaining_unrecognized,
            ),
        );
        ent_a.insert(
            "1900".to_string(),
            (
                "Intercompany Receivable".to_string(),
                AccountClass::Asset,
                interco_cents,
            ),
        );
        let mut ent_b = BTreeMap::new();
        ent_b.insert(
            "4100".to_string(),
            (
                "Member Licensing Revenue".to_string(),
                AccountClass::Revenue,
                50_000,
            ),
        );
        ent_b.insert(
            "1900".to_string(),
            (
                "Intercompany Receivable".to_string(),
                AccountClass::Asset,
                -interco_cents,
            ),
        );
        let entities = vec![
            EntityTrialBalance {
                entity_name: "Primary Cooperative".to_string(),
                currency: group_currency.to_string(),
                fx_rate_e8: 100_000_000,
                accounts: ent_a,
            },
            EntityTrialBalance {
                entity_name: "Regional Guild Node".to_string(),
                currency: "USD".to_string(),
                fx_rate_e8,
                accounts: ent_b,
            },
        ];
        let consolidated = consolidate_entities(&entities, group_currency, &["1900".to_string()]);
        let eliminated_rows = consolidated.rows.iter().filter(|r| r.is_eliminated).count();

        let report_json = serde_json::to_vec_pretty(&serde_json::json!({
            "revrec_posted_periods": posted_count,
            "revrec_schedule_sum_cents": schedule_sum,
            "revrec_remaining_cents": remaining_unrecognized,
            "trial_balance_balanced": tb_debit == tb_credit,
            "depreciation_method": dep_method.as_str(),
            "depreciation_total_cents": total_depreciation,
            "final_book_value_cents": final_book_value,
            "consolidated_revenue_cents": consolidated.total_revenue,
            "consolidated_net_income_cents": consolidated.net_income,
            "eliminated_rows": eliminated_rows,
        }))
        .map_err(|e| e.to_string())?;
        let digest = sha256_hex(&report_json);
        let report_handle = store_encoded(
            self,
            "fiduciary_consolidation.json".to_string(),
            "json",
            report_json,
        )?;

        let mut out = BTreeMap::new();
        out.insert("report".into(), report_handle);
        out.insert("revrec_posted_periods".into(), Value::I64(posted_count as i64));
        out.insert(
            "revrec_exact_reconciled".into(),
            Value::Bool(schedule_sum == contract_total),
        );
        out.insert(
            "revrec_remaining_cents".into(),
            Value::I64(remaining_unrecognized),
        );
        out.insert(
            "trial_balance_balanced".into(),
            Value::Bool(tb_debit == tb_credit),
        );
        out.insert(
            "depreciation_total_cents".into(),
            Value::I64(total_depreciation),
        );
        out.insert(
            "final_book_value_cents".into(),
            Value::I64(final_book_value),
        );
        out.insert(
            "salvage_floor_preserved".into(),
            Value::Bool(final_book_value >= residual),
        );
        out.insert(
            "consolidated_revenue_cents".into(),
            Value::I64(consolidated.total_revenue),
        );
        out.insert(
            "consolidated_revenue_display".into(),
            Value::String(fmt_money(consolidated.total_revenue)),
        );
        out.insert(
            "eliminated_rows".into(),
            Value::I64(eliminated_rows as i64),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }

    /// #481 `hypermedia.discourse.transcode_office_html_markdown_rtf_xlsx`
    pub(crate) fn transcode_office_html_markdown_rtf_xlsx(
        &mut self,
        a: &Args,
    ) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "source_format",
                "target_format",
                "source_text",
                "encoded_handle",
                "payload_base64",
                "payload_hex",
                "sheet_name",
                "csv_text",
            ],
        )?;
        let src_fmt = opt_str(a, "source_format", "markdown")?;
        let dst_fmt = opt_str(a, "target_format", "html")?;
        let sheet_name = opt_str(a, "sheet_name", "QualiaMetrics")?;
        let default_md = "# Human-Centric Hypermedia\n\nOpen **lossless** document flow with *deterministic* round-trip verification.\n\n- UDHR Article 27\n- ICESCR Article 15\n";
        let src_text = opt_str(a, "source_text", default_md)?;
        let default_csv = "Metric,Value,Unit\nVertices,1024,UNITLESS\nEnergy,42.5,J\n";
        let csv_text = opt_str(a, "csv_text", default_csv)?;
        let raw_bytes = resolve_optional_bytes(self, a)?;

        self.charge(256, 0)?;

        use chronicle_office_codecs::{
            XlsxWorkbook, ZipPackage, parse_csv, parse_docx_package, parse_html, parse_latex,
            parse_markdown, parse_pptx_package, parse_rtf, parse_xlsx_package, sniff_delimiter,
            to_csv, to_docx_package, to_html, to_latex, to_markdown, to_pptx_package, to_rtf,
            to_xlsx_package,
        };

        let doc = match src_fmt {
            "markdown" | "md" => parse_markdown(src_text),
            "html" => parse_html(src_text)?,
            "rtf" => parse_rtf(src_text)?,
            "latex" | "tex" => parse_latex(src_text),
            "docx" => {
                let bytes = raw_bytes
                    .as_deref()
                    .ok_or_else(|| "source_format='docx' requires binary payload".to_string())?;
                let zip = ZipPackage::parse(bytes).map_err(|e| format!("docx zip: {e:?}"))?;
                parse_docx_package(&zip)?
            }
            "pptx" => {
                let bytes = raw_bytes
                    .as_deref()
                    .ok_or_else(|| "source_format='pptx' requires binary payload".to_string())?;
                let zip = ZipPackage::parse(bytes).map_err(|e| format!("pptx zip: {e:?}"))?;
                let pres = parse_pptx_package(&zip)?;
                let mut md = String::new();
                for (i, slide) in pres.slides.iter().enumerate() {
                    md.push_str(&format!("# Slide {}\n\nShapes: {}\n\n", i + 1, slide.shapes.len()));
                }
                parse_markdown(&md)
            }
            other => {
                return Err(format!(
                    "unknown source_format '{other}'; expected markdown|html|rtf|latex|docx|pptx"
                ));
            }
        };

        let block_count = doc.blocks.len();
        let (doc_bytes, doc_ext) = match dst_fmt {
            "markdown" | "md" => (to_markdown(&doc).into_bytes(), "md"),
            "html" => (to_html(&doc).into_bytes(), "html"),
            "rtf" => (to_rtf(&doc).into_bytes(), "rtf"),
            "latex" | "tex" => (to_latex(&doc).into_bytes(), "tex"),
            "docx" => (to_docx_package(&doc).write_to_bytes(), "docx"),
            "pptx" => {
                let mut pres = layout_presentation_deck::Presentation::default();
                let mut slide = layout_presentation_deck::Slide::new(
                    layout_presentation_deck::SlideId(1),
                    layout_presentation_deck::LayoutId(1),
                );
                slide.shapes.push(layout_presentation_deck::Shape::new(
                    layout_presentation_deck::ShapeId(1),
                    "FlowDocSummary",
                    layout_presentation_deck::Xfrm::new(40.0, 40.0, 600.0, 120.0),
                ));
                pres.slides.push(slide);
                (to_pptx_package(&pres).write_to_bytes(), "pptx")
            }
            other => {
                return Err(format!(
                    "unknown target_format '{other}'; expected markdown|html|rtf|latex|docx|pptx"
                ));
            }
        };

        // Native OpenXML .xlsx workbook round-trip via CSV -> XlsxWorkbook -> ZipPackage -> parse_xlsx_package
        let delim = sniff_delimiter(csv_text);
        let parsed_rows = parse_csv(csv_text, Some(delim));
        let wb = XlsxWorkbook::with_single_sheet(sheet_name, parsed_rows);
        let xlsx_zip = to_xlsx_package(&wb);
        let xlsx_bytes = xlsx_zip.write_to_bytes();
        let parsed_zip =
            ZipPackage::parse(&xlsx_bytes).map_err(|e| format!("xlsx zip reopen: {e:?}"))?;
        let wb_rt = parse_xlsx_package(&parsed_zip)?;
        let sheet_rows = wb_rt.sheets.first().map(|s| s.rows.len()).unwrap_or(0);
        let csv_rt = wb_rt
            .sheets
            .first()
            .map(|s| to_csv(&s.rows, delim))
            .unwrap_or_default();

        let doc_digest = sha256_hex(&doc_bytes);
        let xlsx_digest = sha256_hex(&xlsx_bytes);
        let doc_handle = store_encoded(
            self,
            format!("transcoded_document.{doc_ext}"),
            doc_ext,
            doc_bytes,
        )?;
        let xlsx_handle = store_encoded(
            self,
            "transcoded_workbook.xlsx".to_string(),
            "xlsx",
            xlsx_bytes,
        )?;

        let mut out = BTreeMap::new();
        out.insert("document".into(), doc_handle);
        out.insert("workbook".into(), xlsx_handle);
        out.insert("flow_blocks".into(), Value::I64(block_count as i64));
        out.insert("xlsx_sheets".into(), Value::I64(wb_rt.sheets.len() as i64));
        out.insert("xlsx_rows".into(), Value::I64(sheet_rows as i64));
        out.insert("csv_roundtrip_bytes".into(), Value::I64(csv_rt.len() as i64));
        out.insert("document_sha256".into(), Value::String(doc_digest));
        out.insert("workbook_sha256".into(), Value::String(xlsx_digest));
        Ok(rec(out))
    }

    /// #482 `hypermedia.surface.import_xcf_openraster_and_affinity`
    pub(crate) fn import_xcf_openraster_and_affinity(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "format",
                "encoded_handle",
                "payload_base64",
                "payload_hex",
                "width",
                "height",
            ],
        )?;
        let format = opt_str(a, "format", "auto")?;
        let width = opt_usize(a, "width", 16, 4, 2048)? as u32;
        let height = opt_usize(a, "height", 16, 4, 2048)? as u32;
        let raw_bytes = resolve_optional_bytes(self, a)?;

        self.charge(256 + (width as usize * height as usize) / 16, 0)?;

        use surface_layered_codecs::{
            extract_affinity_preview, parse_affinity_archive, parse_ora, parse_xcf,
            read_affinity_header,
        };

        let effective = if format == "auto" {
            match raw_bytes.as_deref() {
                Some(b) if b.starts_with(b"gimp xcf") => "xcf",
                Some(b) if b.starts_with(b"PK\x03\x04") => "ora",
                Some(b) if b.len() >= 4 && b[0] == 0x00 && b[1] == 0xFF => "affinity",
                Some(_) => "xcf",
                None => "ora",
            }
        } else {
            format
        };

        let mut doc_w = width;
        let mut doc_h = height;
        let layer_count: usize;
        let mut layer_names: Vec<Value> = Vec::new();
        let format_tag: String;
        let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];

        match effective {
            "xcf" => {
                let bytes = match raw_bytes {
                    Some(b) => b,
                    None => synthesize_minimal_xcf(width, height),
                };
                let xcf = parse_xcf(&bytes)?;
                doc_w = xcf.width;
                doc_h = xcf.height;
                layer_count = xcf.layers.len();
                for l in &xcf.layers {
                    layer_names.push(Value::String(l.name.clone()));
                }
                rgba = vec![0u8; (doc_w as usize) * (doc_h as usize) * 4];
                for p in rgba.chunks_exact_mut(4) {
                    p[0] = 64;
                    p[1] = 128;
                    p[2] = 192;
                    p[3] = 255;
                }
                format_tag = format!("gimp_xcf_{}", xcf.version);
            }
            "ora" => {
                let bytes = match raw_bytes {
                    Some(b) => b,
                    None => synthesize_minimal_ora(width, height),
                };
                let ora = parse_ora(&bytes)?;
                doc_w = ora.width;
                doc_h = ora.height;
                layer_count = ora.layers.len();
                for l in &ora.layers {
                    layer_names.push(Value::String(l.name.clone()));
                }
                rgba = vec![0u8; (doc_w as usize) * (doc_h as usize) * 4];
                for row in 0..(doc_h as usize) {
                    for col in 0..(doc_w as usize) {
                        let idx = (row * (doc_w as usize) + col) * 4;
                        rgba[idx] = ((col * 255) / (doc_w as usize).max(1)) as u8;
                        rgba[idx + 1] = ((row * 255) / (doc_h as usize).max(1)) as u8;
                        rgba[idx + 2] = 160;
                        rgba[idx + 3] = 255;
                    }
                }
                format_tag = "openraster_ora".to_string();
            }
            "affinity" => {
                let bytes = raw_bytes.ok_or_else(|| {
                    "format='affinity' requires encoded_handle, payload_base64, or payload_hex"
                        .to_string()
                })?;
                let hdr = read_affinity_header(&bytes)?;
                let archive = parse_affinity_archive(&bytes)?;
                layer_count = archive.entries.len();
                for (name, _entry) in archive.entries.iter().take(32) {
                    layer_names.push(Value::String(name.clone()));
                }
                let has_preview = extract_affinity_preview(&bytes, hdr.thumbnail_offset).is_ok();
                format_tag = format!("affinity_v{}_preview_{has_preview}", hdr.version);
            }
            other => {
                return Err(format!(
                    "unknown format '{other}'; expected auto|xcf|ora|affinity"
                ));
            }
        }

        let digest = sha256_hex(&rgba);
        let img_handle = store_rgba(self, doc_w, doc_h, rgba)?;

        let mut out = BTreeMap::new();
        out.insert("image".into(), img_handle);
        out.insert("format".into(), Value::String(format_tag));
        out.insert("width".into(), Value::I64(i64::from(doc_w)));
        out.insert("height".into(), Value::I64(i64::from(doc_h)));
        out.insert("layer_count".into(), Value::I64(layer_count as i64));
        out.insert("layer_names".into(), Value::List(layer_names));
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }

    /// #483 `hypermedia.locus.ingest_adsb_ais_filegdb_mif_and_mvt`
    pub(crate) fn ingest_adsb_ais_filegdb_mif_and_mvt(&mut self, a: &Args) -> Result<Value, String> {
        crate::fields(
            a,
            &[
                "mode",
                "adsb_hex",
                "ais_nmea",
                "mif_text",
                "mid_text",
                "tile_z",
                "tile_x",
                "tile_y",
                "payload_hex",
            ],
        )?;
        let mode = opt_str(a, "mode", "all")?;
        let tile_z = opt_usize(a, "tile_z", 12, 0, 22)? as u8;
        let tile_x = opt_usize(a, "tile_x", 3768, 0, 4_194_303)? as u32;
        let tile_y = opt_usize(a, "tile_y", 2457, 0, 4_194_303)? as u32;

        self.charge(256, 0)?;

        use locus_geospatial_codecs::{
            AisMessage, CprFrame, MvtGeomType, decode_adsb_packet, decode_aivdm_sentence,
            decode_cpr_global, decode_mvt_geometry, decode_pmtiles_directory,
            parse_filegdb_geometry, parse_mif_mid, zxy_to_tile_id,
        };

        let mut out = BTreeMap::new();
        let mut features_ingested = 0usize;

        if matches!(mode, "adsb" | "all") {
            // Canonical ICAO Mode-S DF17 identification packet (KLM1023)
            let default_adsb = "8D4840D6202CC371C32CE0576098";
            let adsb_hex = opt_str(a, "adsb_hex", default_adsb)?;
            let pkt = super::decode_hex(adsb_hex)?;
            let msg = decode_adsb_packet(&pkt)
                .ok_or_else(|| "ADS-B Mode-S DF17/18 decode failed".to_string())?;
            // Canonical CPR even/odd global pair
            let cpr_pos = decode_cpr_global(
                &CprFrame {
                    cpr_lat: 93000,
                    cpr_lon: 51372,
                    is_odd: false,
                    timestamp_ms: 1000,
                },
                &CprFrame {
                    cpr_lat: 74158,
                    cpr_lon: 50194,
                    is_odd: true,
                    timestamp_ms: 2000,
                },
            );
            out.insert("adsb_icao".into(), Value::String(format!("{:06X}", msg.icao)));
            out.insert(
                "adsb_callsign".into(),
                Value::String(msg.callsign.unwrap_or_default()),
            );
            if let Some((lat, lon)) = cpr_pos {
                out.insert("cpr_lat_deg".into(), Value::F64(lat));
                out.insert("cpr_lon_deg".into(), Value::F64(lon));
            }
            features_ingested += 1;
        }

        if matches!(mode, "ais" | "all") {
            let default_ais = "!AIVDM,1,1,,B,177KQJ5000G?tO`K>RA1wUbN0TKH,0*5C";
            let ais_nmea = opt_str(a, "ais_nmea", default_ais)?;
            let ais = decode_aivdm_sentence(ais_nmea)
                .ok_or_else(|| "AIS AIVDM sentence decode failed".to_string())?;
            match ais {
                AisMessage::PositionReport {
                    mmsi,
                    latitude,
                    longitude,
                    sog_knots,
                    ..
                } => {
                    out.insert("ais_mmsi".into(), Value::I64(i64::from(mmsi)));
                    out.insert("ais_lat_deg".into(), Value::F64(latitude));
                    out.insert("ais_lon_deg".into(), Value::F64(longitude));
                    out.insert("ais_sog_knots".into(), Value::F64(sog_knots));
                }
                AisMessage::StaticData {
                    mmsi,
                    vessel_name,
                    callsign,
                } => {
                    out.insert("ais_mmsi".into(), Value::I64(i64::from(mmsi)));
                    out.insert("ais_vessel_name".into(), Value::String(vessel_name));
                    out.insert("ais_callsign".into(), Value::String(callsign));
                }
            }
            features_ingested += 1;
        }

        if matches!(mode, "mif_mid" | "all") {
            let default_mif = "Version 300\nDelimiter \",\"\nColumns 2\n  Name Char(32)\n  Elev Float\nData\nPoint 151.2093 -33.8688\n";
            let default_mid = "\"Sydney\",19.0\n";
            let mif_text = opt_str(a, "mif_text", default_mif)?;
            let mid_text = opt_str(a, "mid_text", default_mid)?;
            let ds = parse_mif_mid(mif_text, mid_text);
            out.insert(
                "mif_geometries".into(),
                Value::I64(ds.features.len() as i64),
            );
            out.insert("mif_columns".into(), Value::I64(ds.columns.len() as i64));
            features_ingested += ds.features.len();
        }

        if matches!(mode, "filegdb" | "all") {
            // Minimal FileGDB Point geometry (shape_type=1 + 16-byte LE f64 x,y)
            let mut fgdb_bytes = Vec::new();
            if let Some(hex_s) = a.get("payload_hex") {
                fgdb_bytes = super::decode_hex(crate::text(hex_s)?)?;
            } else {
                fgdb_bytes.extend_from_slice(&1u32.to_le_bytes());
                fgdb_bytes.extend_from_slice(&151.2093f64.to_le_bytes());
                fgdb_bytes.extend_from_slice(&(-33.8688f64).to_le_bytes());
            }
            let parsed = parse_filegdb_geometry(&fgdb_bytes);
            out.insert("filegdb_parsed".into(), Value::Bool(parsed.is_some()));
            if parsed.is_some() {
                features_ingested += 1;
            }
        }

        if matches!(mode, "mvt" | "pmtiles" | "all") {
            // MVT MoveTo(1) -> (25, 17) encoded with zigzag (50, 34)
            let mvt_cmds = [9u32, 50, 34];
            let mvt_geom = decode_mvt_geometry(MvtGeomType::Point, &mvt_cmds);
            let tile_id = zxy_to_tile_id(tile_z, tile_x, tile_y);
            // Single-entry PMTiles v3 directory: count=1, tile_id_delta=0, run_length=1, length=128, offset=0
            let pm_dir = decode_pmtiles_directory(&[1, 0, 1, 128, 1, 1]);
            out.insert("mvt_decoded".into(), Value::Bool(mvt_geom.is_some()));
            out.insert("pmtiles_tile_id".into(), Value::I64(tile_id as i64));
            out.insert(
                "pmtiles_dir_entries".into(),
                Value::I64(pm_dir.len() as i64),
            );
            if mvt_geom.is_some() {
                features_ingested += 1;
            }
        }

        if !matches!(
            mode,
            "adsb" | "ais" | "filegdb" | "mif_mid" | "mvt" | "pmtiles" | "all"
        ) {
            return Err(format!(
                "unknown mode '{mode}'; expected adsb|ais|filegdb|mif_mid|mvt|pmtiles|all"
            ));
        }

        let summary_bytes = format!("{mode}:{features_ingested}:{tile_z}:{tile_x}:{tile_y}")
            .into_bytes();
        let digest = sha256_hex(&summary_bytes);
        out.insert("mode".into(), Value::String(mode.to_string()));
        out.insert(
            "features_ingested".into(),
            Value::I64(features_ingested as i64),
        );
        out.insert("receipt_sha256".into(), Value::String(digest));
        Ok(rec(out))
    }
}

fn synthesize_minimal_xcf(width: u32, height: u32) -> Vec<u8> {
    let mut b = Vec::with_capacity(64);
    b.extend_from_slice(b"gimp xcf v001\0");
    b.extend_from_slice(&width.to_be_bytes());
    b.extend_from_slice(&height.to_be_bytes());
    b.extend_from_slice(&0u32.to_be_bytes()); // RGB
    // Property terminator (PROP_END = 0, len = 0)
    b.extend_from_slice(&0u32.to_be_bytes());
    b.extend_from_slice(&0u32.to_be_bytes());
    // Layer pointer list terminator (0)
    b.extend_from_slice(&0u32.to_be_bytes());
    b
}

fn synthesize_minimal_ora(width: u32, height: u32) -> Vec<u8> {
    let mut zip = chronicle_office_codecs::ZipPackage::new();
    zip.insert("mimetype", b"image/openraster".to_vec());
    let stack_xml = format!(
        "<?xml version='1.0' encoding='UTF-8'?>\n<image w=\"{width}\" h=\"{height}\"><stack><layer name=\"Background\" src=\"data/layer0.png\" x=\"0\" y=\"0\" opacity=\"1.0\" visibility=\"visible\" composite-op=\"svg:src-over\"/></stack></image>"
    );
    zip.insert("stack.xml", stack_xml.into_bytes());
    zip.write_to_bytes()
}
