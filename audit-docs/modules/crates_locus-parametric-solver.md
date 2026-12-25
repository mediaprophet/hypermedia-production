# `crates/locus-parametric-solver`

> **GENERATED — do not edit.** Regenerate with `audit docs`.
>
> **Agent verification protocol:** before implementing, renaming, or claiming
> a function/module does not exist, grep `FUNCTIONS.md` (and the relevant
> `modules/*.md`) for the name or related terms. If it appears here, it exists
> at the listed `path:line` — read the source before writing anything new.
> Absence from this index means absence from the codebase as of the
> generation timestamp, not a guess.


_`locus-parametric-solver` — Categorical 2D sketch constraint solver and CAD typography.

Provides:
- Weighted minimum-norm damped Gauss-Newton (Levenberg-Marquardt) 2D parametric sketch constraint solver (`solver`)
- Conflict detection and minimal conflicting subset reporting
- Over-constraint / redundancy check via Jacobian rank
- Parametric formula expression evaluator with dependency environment and cycle detection
- Heuristic autoconstrain inference across geometric primitives
- Single-stroke CAM/plotter stick font polyline evaluator (`typography::stroke`)
- AutoCAD MTEXT formatting parser, control code decoder, and word wrap layout engine (`typography::mtext`)_

| function | arity | location | domains | doc |
|---|---|---|---|---|
| `impl Default for InferOptions::default` | 0 | `crates/locus-parametric-solver/src/solver/auto.rs:21` | - |  |
| `collect` | 1 | `crates/locus-parametric-solver/src/solver/auto.rs:36` | - |  |
| `ang_between` | 2 | `crates/locus-parametric-solver/src/solver/auto.rs:101` | 2d |  |
| `infer` | 2 | `crates/locus-parametric-solver/src/solver/auto.rs:110` | - |  |
| `impl fmt::Display for SolveError::fmt` | 2 | `crates/locus-parametric-solver/src/solver/conflict.rs:23` | - |  |
| `ids_text` | 1 | `crates/locus-parametric-solver/src/solver/conflict.rs:39` | - |  |
| `eval_target` | 2 | `crates/locus-parametric-solver/src/solver/conflict.rs:62` | - | Evaluates target value for dimensional constraints from environment. |
| `check_redundancy` | 4 | `crates/locus-parametric-solver/src/solver/conflict.rs:80` | - | Check if a candidate constraint is redundant with existing active constraints. |
| `solve_system` | 4 | `crates/locus-parametric-solver/src/solver/conflict.rs:109` | numerics | Solve the constraint system on the given model entities. |
| `impl fmt::Display for ExprError::fmt` | 2 | `crates/locus-parametric-solver/src/solver/expr.rs:24` | - |  |
| `valid_name` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:46` | - |  |
| `impl Parser<'_>::ws` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:61` | - |  |
| `impl Parser<'_>::peek` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:66` | - |  |
| `impl Parser<'_>::enter` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:70` | - |  |
| `impl Parser<'_>::sum` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:78` | - |  |
| `impl Parser<'_>::product` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:89` | - |  |
| `impl Parser<'_>::unary` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:98` | - |  |
| `impl Parser<'_>::atom` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:117` | - |  |
| `impl Parser<'_>::number` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:137` | - |  |
| `impl Parser<'_>::name` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:153` | - |  |
| `parse` | 1 | `crates/locus-parametric-solver/src/solver/expr.rs:171` | - |  |
| `impl Env::new` | 0 | `crates/locus-parametric-solver/src/solver/expr.rs:198` | - |  |
| `impl Env::insert` | 3 | `crates/locus-parametric-solver/src/solver/expr.rs:201` | - |  |
| `impl Env::eval` | 2 | `crates/locus-parametric-solver/src/solver/expr.rs:204` | - |  |
| `impl Env::eval_ast` | 3 | `crates/locus-parametric-solver/src/solver/expr.rs:209` | - |  |
| `max_abs` | 1 | `crates/locus-parametric-solver/src/solver/lm.rs:18` | - |  |
| `norm2` | 1 | `crates/locus-parametric-solver/src/solver/lm.rs:28` | - |  |
| `jacobian` | 4 | `crates/locus-parametric-solver/src/solver/lm.rs:33` | - | Numerical Jacobian over the free parameters (row-major, rows x free.len()). |
| `solve_dense` | 3 | `crates/locus-parametric-solver/src/solver/lm.rs:72` | numerics | Solve the dense system `a y = b` (n x n, row-major) by Gaussian elimination with partial pivoting. |
| `rank` | 3 | `crates/locus-parametric-solver/src/solver/lm.rs:119` | numerics | Numerical rank of a row-major `rows x cols` matrix (rows normalised first). |
| `solve` | 6 | `crates/locus-parametric-solver/src/solver/lm.rs:172` | numerics | Run the damped Levenberg-Marquardt solver from `x0`. Only `free` parameters change. |
| `impl Handle::new` | 1 | `crates/locus-parametric-solver/src/solver/model.rs:24` | - |  |
| `impl Sub::parse` | 1 | `crates/locus-parametric-solver/src/solver/model.rs:43` | - |  |
| `impl GeomRef::new` | 2 | `crates/locus-parametric-solver/src/solver/model.rs:80` | - |  |
| `impl GeomRef::whole` | 1 | `crates/locus-parametric-solver/src/solver/model.rs:83` | - |  |
| `p2` | 2 | `crates/locus-parametric-solver/src/solver/model.rs:155` | 2d |  |
| `impl Model::build` | 1 | `crates/locus-parametric-solver/src/solver/model.rs:160` | - |  |
| `impl Model::slot` | 2 | `crates/locus-parametric-solver/src/solver/model.rs:219` | - |  |
| `impl Model::point` | 3 | `crates/locus-parametric-solver/src/solver/model.rs:223` | 2d |  |
| `impl Model::line` | 3 | `crates/locus-parametric-solver/src/solver/model.rs:274` | 2d |  |
| `impl Model::circle` | 3 | `crates/locus-parametric-solver/src/solver/model.rs:292` | 2d |  |
| `impl Model::arc` | 3 | `crates/locus-parametric-solver/src/solver/model.rs:300` | 2d |  |
| `impl Model::extract` | 3 | `crates/locus-parametric-solver/src/solver/model.rs:314` | - | Extract updated entity from solved parameters. |
| `impl ConstraintKind::is_dimensional` | 1 | `crates/locus-parametric-solver/src/solver/residual.rs:39` | - |  |
| `impl ConstraintKind::name` | 1 | `crates/locus-parametric-solver/src/solver/residual.rs:48` | - |  |
| `dir_n` | 2 | `crates/locus-parametric-solver/src/solver/residual.rs:111` | 2d |  |
| `sgn` | 1 | `crates/locus-parametric-solver/src/solver/residual.rs:117` | - |  |
| `wrap` | 1 | `crates/locus-parametric-solver/src/solver/residual.rs:121` | - |  |
| `r_at` | 2 | `crates/locus-parametric-solver/src/solver/residual.rs:127` | - |  |
| `impl Built::new` | 4 | `crates/locus-parametric-solver/src/solver/residual.rs:132` | - |  |
| `impl Built::eval` | 4 | `crates/locus-parametric-solver/src/solver/residual.rs:352` | - |  |
| `r_at_self` | 2 | `crates/locus-parametric-solver/src/solver/residual.rs:584` | - |  |
| `pad` | 2 | `crates/locus-parametric-solver/src/solver/residual.rs:588` | - |  |
| `test_dense_linear_solver_and_rank` | 0 | `crates/locus-parametric-solver/src/tests.rs:17` | numerics |  |
| `test_lm_minimum_norm` | 0 | `crates/locus-parametric-solver/src/tests.rs:33` | - |  |
| `test_parametric_sketch_horizontal_and_distance` | 0 | `crates/locus-parametric-solver/src/tests.rs:43` | - |  |
| `test_coincident_and_tangent_solve` | 0 | `crates/locus-parametric-solver/src/tests.rs:97` | numerics |  |
| `test_conflict_detection_fails_closed` | 0 | `crates/locus-parametric-solver/src/tests.rs:151` | - |  |
| `test_expression_evaluation` | 0 | `crates/locus-parametric-solver/src/tests.rs:190` | - |  |
| `test_autoconstrain_inference` | 0 | `crates/locus-parametric-solver/src/tests.rs:211` | - |  |
| `test_single_stroke_cam_rendering` | 0 | `crates/locus-parametric-solver/src/tests.rs:254` | - |  |
| `test_mtext_parsing_and_layout` | 0 | `crates/locus-parametric-solver/src/tests.rs:265` | - |  |
| `decode_controls` | 1 | `crates/locus-parametric-solver/src/typography/mtext.rs:16` | - | Decode `%%` control codes: |
| `plain_mtext` | 1 | `crates/locus-parametric-solver/src/typography/mtext.rs:62` | - | Convert MTEXT formatting codes to plain text with `\n` line breaks. |
| `impl Default for MTextParams::default` | 0 | `crates/locus-parametric-solver/src/typography/mtext.rs:143` | - |  |
| `layout_mtext` | 2 | `crates/locus-parametric-solver/src/typography/mtext.rs:174` | - | Layout an MTEXT string into positioned lines and strokes. |
| `glyph` | 1 | `crates/locus-parametric-solver/src/typography/stroke.rs:14` | - |  |
| `char_advance` | 1 | `crates/locus-parametric-solver/src/typography/stroke.rs:119` | - |  |
| `decode_stroke` | 1 | `crates/locus-parametric-solver/src/typography/stroke.rs:127` | 2d |  |
| `layout_stroke_line` | 4 | `crates/locus-parametric-solver/src/typography/stroke.rs:162` | - |  |
