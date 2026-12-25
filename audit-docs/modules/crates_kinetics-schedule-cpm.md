# `crates/kinetics-schedule-cpm`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_`kinetics-schedule-cpm`

UI-agnostic project schedule and CPM computation engine:
- Unified document model (`model`)
- CPM forward/backward passes, EVM, levelling, Monte Carlo (`schedule`)
- Multi-format import/export & SVG Gantt chart renderer (`format`)
- Content-addressed immutable change DAG and role enforcement (`change_dag`)_

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl SyncRole::as_str` | 1 | `crates/kinetics-schedule-cpm/src/change_dag.rs:35` | - |  |
| `impl SyncRole::parse` | 1 | `crates/kinetics-schedule-cpm/src/change_dag.rs:45` | - |  |
| `impl SyncRole::can_read` | 1 | `crates/kinetics-schedule-cpm/src/change_dag.rs:55` | - |  |
| `impl SyncRole::can_comment` | 1 | `crates/kinetics-schedule-cpm/src/change_dag.rs:59` | - |  |
| `impl SyncRole::can_write_tasks` | 1 | `crates/kinetics-schedule-cpm/src/change_dag.rs:66` | - |  |
| `impl SyncRole::can_manage_roles` | 1 | `crates/kinetics-schedule-cpm/src/change_dag.rs:70` | - |  |
| `impl SyncRole::allows_command` | 2 | `crates/kinetics-schedule-cpm/src/change_dag.rs:74` | - |  |
| `impl fmt::Display for SyncError::fmt` | 2 | `crates/kinetics-schedule-cpm/src/change_dag.rs:109` | - |  |
| `impl ChangeEnvelope::new` | 6 | `crates/kinetics-schedule-cpm/src/change_dag.rs:156` | - |  |
| `impl ChangeDag::new` | 0 | `crates/kinetics-schedule-cpm/src/change_dag.rs:194` | - |  |
| `impl ChangeDag::record_command` | 5 | `crates/kinetics-schedule-cpm/src/change_dag.rs:198` | - |  |
| `impl ChangeDag::add_comment` | 5 | `crates/kinetics-schedule-cpm/src/change_dag.rs:229` | - |  |
| `impl ChangeDag::merge_remote` | 2 | `crates/kinetics-schedule-cpm/src/change_dag.rs:263` | - |  |
| `impl ChangeDag::inspect_post_merge_conflicts` | 2 | `crates/kinetics-schedule-cpm/src/change_dag.rs:282` | - |  |
| `extract_mentions` | 1 | `crates/kinetics-schedule-cpm/src/change_dag.rs:320` | - |  |
| `fnv1a_hex` | 1 | `crates/kinetics-schedule-cpm/src/change_dag.rs:336` | - |  |
| `change_dag_records_and_enforces_roles` | 0 | `crates/kinetics-schedule-cpm/src/change_dag.rs:350` | - |  |
| `comments_and_mentions` | 0 | `crates/kinetics-schedule-cpm/src/change_dag.rs:370` | - |  |
| `merge_remote_idempotent` | 0 | `crates/kinetics-schedule-cpm/src/change_dag.rs:384` | - |  |
| `impl fmt::Display for FormatError::fmt` | 2 | `crates/kinetics-schedule-cpm/src/format.rs:28` | - |  |
| `check_size` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:38` | - |  |
| `to_json` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:47` | - |  |
| `from_json` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:51` | - |  |
| `to_csv` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:65` | - |  |
| `from_csv` | 2 | `crates/kinetics-schedule-cpm/src/format.rs:109` | - |  |
| `parse_pred_token` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:194` | - |  |
| `csv_escape` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:225` | - |  |
| `split_csv_row` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:233` | - |  |
| `to_jira_json` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:260` | - |  |
| `to_mspdi_xml` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:310` | - |  |
| `from_mspdi_xml` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:389` | - |  |
| `parse_iso8601_duration_days` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:499` | - |  |
| `xml_escape` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:518` | - |  |
| `xml_unescape` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:526` | - |  |
| `extract_tag` | 2 | `crates/kinetics-schedule-cpm/src/format.rs:534` | - |  |
| `extract_blocks` | 2 | `crates/kinetics-schedule-cpm/src/format.rs:542` | - |  |
| `to_primavera_xer` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:561` | - |  |
| `from_primavera_xer` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:662` | - |  |
| `clean_tab` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:817` | - |  |
| `render_gantt_svg` | 1 | `crates/kinetics-schedule-cpm/src/format.rs:821` | - |  |
| `json_and_csv_round_trip` | 0 | `crates/kinetics-schedule-cpm/src/format.rs:947` | - |  |
| `mspdi_and_xer_export` | 0 | `crates/kinetics-schedule-cpm/src/format.rs:960` | - |  |
| `svg_gantt_renders` | 0 | `crates/kinetics-schedule-cpm/src/format.rs:978` | - |  |
| `impl fmt::Display for CoreError::fmt` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:19` | - |  |
| `impl ItemKind::as_str` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:43` | - |  |
| `impl ItemKind::parse` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:54` | - |  |
| `impl TaskStatus::as_str` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:88` | - |  |
| `impl TaskStatus::label` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:99` | - |  |
| `impl TaskStatus::parse` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:110` | - |  |
| `impl Priority::as_str` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:138` | - |  |
| `impl Priority::parse` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:147` | - |  |
| `impl Priority::weight` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:156` | - |  |
| `impl DepKind::code` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:180` | - |  |
| `impl DepKind::parse` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:189` | - |  |
| `impl TaskConstraint::label` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:214` | - |  |
| `impl TaskConstraint::parse` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:227` | - |  |
| `impl fmt::Display for FieldValue::fmt` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:252` | - |  |
| `impl Task::new` | 5 | `crates/kinetics-schedule-cpm/src/model.rs:307` | - |  |
| `impl Task::pert_expected_days` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:354` | - |  |
| `impl Task::pert_std_dev` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:365` | - |  |
| `impl Task::wbs_depth` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:372` | - |  |
| `impl Resource::rate_on_day` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:412` | - |  |
| `impl Default for Calendar::default` | 0 | `crates/kinetics-schedule-cpm/src/model.rs:444` | - |  |
| `impl Calendar::work_day_to_calendar_day` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:456` | - |  |
| `impl Default for Project::default` | 0 | `crates/kinetics-schedule-cpm/src/model.rs:533` | - |  |
| `impl Project::new` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:539` | - |  |
| `impl Project::repair_counters` | 1 | `crates/kinetics-schedule-cpm/src/model.rs:565` | - |  |
| `impl Project::add_task` | 4 | `crates/kinetics-schedule-cpm/src/model.rs:599` | - |  |
| `impl Project::task` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:625` | - |  |
| `impl Project::task_mut` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:629` | - |  |
| `impl Project::delete_task` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:633` | - |  |
| `impl Project::add_dependency` | 5 | `crates/kinetics-schedule-cpm/src/model.rs:650` | - |  |
| `impl Project::remove_dependency` | 3 | `crates/kinetics-schedule-cpm/src/model.rs:686` | - |  |
| `impl Project::add_resource` | 5 | `crates/kinetics-schedule-cpm/src/model.rs:693` | - |  |
| `impl Project::assign_resource` | 4 | `crates/kinetics-schedule-cpm/src/model.rs:722` | - |  |
| `impl Project::add_sprint` | 6 | `crates/kinetics-schedule-cpm/src/model.rs:751` | - |  |
| `impl Project::planned_task_cost` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:772` | - |  |
| `impl Project::capture_baseline` | 2 | `crates/kinetics-schedule-cpm/src/model.rs:786` | - |  |
| `impl Project::sample_launch_program` | 0 | `crates/kinetics-schedule-cpm/src/model.rs:809` | - |  |
| `sample_program_builds_and_tracks_costs` | 0 | `crates/kinetics-schedule-cpm/src/model.rs:1016` | - |  |
| `calendar_skips_weekends_and_holidays` | 0 | `crates/kinetics-schedule-cpm/src/model.rs:1025` | - |  |
| `impl fmt::Display for SchedError::fmt` | 2 | `crates/kinetics-schedule-cpm/src/schedule.rs:33` | - |  |
| `topological_sort` | 1 | `crates/kinetics-schedule-cpm/src/schedule.rs:55` | graph | Topologically sort task indices, returning [`SchedError::CycleDetected`] if any cycle exists. |
| `schedule_project` | 1 | `crates/kinetics-schedule-cpm/src/schedule.rs:113` | - | Run CPM forward and backward pass on `project`, updating every task's schedule fields in place. |
| `compute_baseline_variance` | 2 | `crates/kinetics-schedule-cpm/src/schedule.rs:325` | - |  |
| `impl WorkloadReport::total_overallocated_days` | 1 | `crates/kinetics-schedule-cpm/src/schedule.rs:376` | - |  |
| `compute_workload` | 1 | `crates/kinetics-schedule-cpm/src/schedule.rs:381` | - |  |
| `level_resources` | 1 | `crates/kinetics-schedule-cpm/src/schedule.rs:459` | - |  |
| `compute_evm` | 2 | `crates/kinetics-schedule-cpm/src/schedule.rs:584` | - |  |
| `planned_fraction_at` | 4 | `crates/kinetics-schedule-cpm/src/schedule.rs:684` | - |  |
| `impl XorShift64::new` | 1 | `crates/kinetics-schedule-cpm/src/schedule.rs:732` | - |  |
| `impl XorShift64::next_u64` | 1 | `crates/kinetics-schedule-cpm/src/schedule.rs:740` | - |  |
| `impl XorShift64::next_f64` | 1 | `crates/kinetics-schedule-cpm/src/schedule.rs:749` | - |  |
| `impl XorShift64::sample_triangular` | 4 | `crates/kinetics-schedule-cpm/src/schedule.rs:753` | - |  |
| `run_monte_carlo` | 3 | `crates/kinetics-schedule-cpm/src/schedule.rs:767` | - |  |
| `cpm_schedules_sample_program` | 0 | `crates/kinetics-schedule-cpm/src/schedule.rs:989` | - |  |
| `evm_computation` | 0 | `crates/kinetics-schedule-cpm/src/schedule.rs:997` | - |  |
| `resource_levelling` | 0 | `crates/kinetics-schedule-cpm/src/schedule.rs:1007` | - |  |
| `monte_carlo_simulation` | 0 | `crates/kinetics-schedule-cpm/src/schedule.rs:1014` | - |  |
