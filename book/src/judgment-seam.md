# Bounded Offline Judgment Seam

Unlike orchestration systems that embed live LLM calls inside every diagnostic step, `badbatch` isolates uncertainty behind two strictly bounded, offline, replayable judgment points.

## Two judgment points only

1. `classification` proposes one of the three reversibility classes (`reversible`, `reversible-with-compensation`, `irreversible`) when an artifact in a stamp stands marked `unclassed`.
2. `compensation-ranking` proposes a numeric `score` in `[0.0, 1.0]` for individual candidate compensations in `badbatch plan`.

Explicitly classed artifacts never query `classification` fixtures, preserving strict determinism whenever the stamp author already recorded the artifact class.

## Envelope validation rules

Recorded JSON fixture files passed via `--fixtures <directory>` are loaded and validated strictly up front. Every file in the directory must obey exact envelope constraints.

- `synthetic` must be boolean `true`. Real traces or external corpus dumps fail validation immediately.
- `judgment_point` must equal `"classification"` or `"compensation-ranking"`.
- Top-level keys, `request` keys, and `response` keys are matched against exact closed schemas with zero unknown fields permitted.
- String lengths, integer magnitudes (`4300` digits max), and nested container depths (`9991` max) obey the parser limits documented in the contract.

## Confidence floor and fail-closed refusal

Every judgment response carries either `"kind": "abstention"` or a finite numeric `confidence` field (`[0.0, 1.0]`).

- For `classification`, probabilities across all three classes must sum to `1.0` within `0.005`, the named `choice` must hold the strict maximum probability matching `confidence`, and `confidence` must satisfy `confidence >= 0.60`.
- If a fixture abstains, falls below `0.60`, fails schema checks, or omits the unclassed artifact altogether, `recall` and `plan` refuse with one error line on stderr and exit status `2`.
- Proposed classifications print with the marker word `proposed` and never overwrite the stamp file.
