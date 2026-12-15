# Solution space: <project name>

What you choose in order to reach the problem space. Each row has a Trace column pointing to exactly one place: a code in `problem-space.md`, "owner chose" (with the A/B question that was asked), "looked up" or "measured" (with the result). A row without a root is flagged red.

The file has two parts of different kinds. Their names follow Zave and Jackson (specification) and Sommerville (system requirements, design specifications) (Zave and Jackson 1997, sections 3 and 6.3):

| Part | What it is | Rerun on change | Who edits |
|---|---|---|---|
| Specification | The promise at the door: what the software takes from and gives to the world. It speaks only of what is visible at the boundary between the software and the environment | Proof 1 (S, K ⊢ R) and Proof 2 | Agent, but it may not break Proof 1 |
| Design | How it works inside the machine: characteristics, models, technology | Only Proof 2 (the software satisfies the Specification) | Agent, freely, as long as the Specification's checks stay green |

Saying anything about the inside of the machine in the Specification is implementation bias: when the design changes, the promise has to change with it, and Proof 1 must be redone for no reason.

Do not record conventions here. A choice that changes nothing in the problem space whichever way it goes (counting from 0 or 1, field names, how whitespace is trimmed) is settled by the builder and pinned by a check in `checks/`.

# Specification: the promise at the door

## 1. System requirements

What the software must do so that the desired world comes about. Say what, not how. Terms: Zave and Jackson 1997 (Specification); INCOSE (design input).

A specification in Zave and Jackson's sense uses only phenomena the software can see (PH of type "environment-controlled, shared" or "machine-controlled"), does not constrain the environment, and does not speak about the future.

| ID | System requirement | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-1 | | PH-… | R-…, CQ-… | `checks/…` |

### Argument: S, K ⊢ R

Each requirement must show which SRs, together with which facts K, make it hold. Status judges the argument only: do the SRs plus K imply the R? Write "met", or "not met: <why>" (Proof 1 reports a "not met" row as red).

| Requirement | System requirements | Domain knowledge | Status |
|---|---|---|---|
| R-1 | SR-… | K-… | |

## 2. Known limitations

What this solution does not promise, known in advance. An R that cannot be proven (no true K, or it would need to constrain the environment) is recorded here and the owner is asked; it is not silently dropped.

| ID | Known limitation | Affects | Trace |
|---|---|---|---|
| KL-1 | | CQ-…, O-… | owner chose / later |

## 3. Slices

Which R ship in which vertical slice, and in what order. A slice is a promise visible at the door: it says which R are delivered this time, not how the inside works. The agent proposes slices from a story map; the owner settles them at **gate 2** (C-68, C-69). Method: README, Gates and slices.

- The first slice is the thinnest one that runs end to end: one R and a few CQ.
- A slice may hold only R confirmed at gate 1.
- A slice must close its own argument: every K its R need exists (looked up or measured) in this slice or an earlier one.
- Status: planned, open, closed. A slice closes only when Proof 1 and Proof 2 are green on its own R; then the owner decides at gate 3.

| ID | Slice | Requirements | Competency questions | Order | Status | Trace |
|---|---|---|---|---|---|---|
| SL-1 | | R-… | CQ-… | 1 | planned | C-… |

# Design: inside the machine

## 4. Architecture characteristics

Qualities to keep, each with a threshold and a measurement the machine can run. Characteristics the customer sees at the door (correctness, response time) are written as SRs in the Specification; here go the internal ones (easy to change, easy to replace, which machines it runs on). Terms: architecture characteristic; the measurement is a fitness function.

| ID | Architecture characteristic | Threshold | Trace | Fitness function |
|---|---|---|---|---|
| AC-1 | | | O-…, AS-… | `checks/…` |

## 5. Bounded contexts

Model boundaries. Split off a new context when a term takes on a different meaning. Terms: DDD (solution space).

| ID | Bounded context | Responsibility | Subdomain | Trace |
|---|---|---|---|---|
| BC-1 | | | SD-… | |

### Ubiquitous language: BC-1

Terms follow SKOS. Unlike the Glossary in the problem space, this is the meaning inside the model, which may be narrower than the customer's words.

| prefLabel | altLabel | definition | example | Glossary term |
|---|---|---|---|---|
| | | | | |

## 6. Decisions

Architecture and technology decisions. Each decision records the options considered. Terms: ADR.

These are public choices (quadrant ②, C-52): the agent decides on its own, but the options and their trade-offs must have a source in the reference corpus (C-54, C-66). The Sources for options column records passage addresses (`isbn-…` section N). If no source can be found, the choice is private: turn it into a ④ row under Unknowns and ask the owner.

A decision that trades one architecture characteristic against another (for example the architecture quantum: how many independently deployable parts, trading cost and operations against independent scaling) is the owner's at gate 2. Its Trace must hold the C row that settled it, not only a source.

Every row needs (SR-44): a Context; at least two Options separated by `;`; a Decision; a Trace holding an R, AC or C code of this dossier; Consequences giving what each option gains and loses; a Compliance cell saying how the decision is kept (an SR code, a path such as `file#function`, or `manual: <reason>`); and a Status, `accepted` or `superseded by D-m`. An old decision is never deleted or overwritten: add a new row and mark the old one superseded (SR-46).

| ID | Context | Options | Sources for options | Decision | Trace | Consequences | Compliance | Status |
|---|---|---|---|---|---|---|---|---|
| D-1 | | A; B | | | | | | |

### Parallel changes

One row each time a component is replaced by building the new one beside the old, moving every caller over, then deleting the old (SR-52). Replacee and Replacer are paths in the repo, separated by `;`. Rationale is the C or D code that caused the replacement. Closes with is the slice by whose closing the old one must be gone. Status is `open` or `closed`. When a decision supersedes another without such a row, write `no parallel change` and a reason in its Consequences.

| ID | Replacee | Replacer | Rationale | Closes with | Status |
|---|---|---|---|---|---|

## 7. Design constraints

Places where the how must be stated. Each row needs a rationale. Terms: INCOSE (implementation requirement treated as constraint).

| ID | Design constraint | Rationale | Trace |
|---|---|---|---|
| CO-1 | | | BP-… |

## 8. File kinds

For a project that already had files before it used this framework (C-150). Each folder gets one kind; a folder with no kind is not adopted yet. The agent sets the kinds a machine can check, and each kind's condition is checked, so a wrong kind turns red. Old records, references or copied code, and the owner's private files are confirmed by the owner one by one, through business questions, and go in `acf.toml`.

| Path | Kind | Evidence |
|---|---|---|
| … | append-only | … |

Kinds checked here so far: `append-only`, a log that only gains lines at its end; any other change to it is red with `acf check --base` (SR-63). `frozen`, an archive that never changes; any change under it, and taking the kind away, is red with `acf check --base` (SR-65). An `append-only` log may become `frozen`, not the other way round. `generated`, content made by a tool: every file under it says so at its start (`@generated` or `do not edit`), or it is red; such files need not trace to an R, and with `acf check --base` a file that existed without the mark at the branch point is red (SR-66). `git-ignored`: a `.gitignore` file of the repo ignores the path and git tracks no file under it, or it is red (SR-66). `abandoned`, left over and no longer used: no other file names it, or it is red; when none does, `acf check` proposes deleting it, and its files still have to trace to an R until they are gone (SR-67). Any other kind is red. Old records and references are confirmed by the owner in `acf.toml` (`legacy_records`, `references`); a row here that overlaps them is red, except an `append-only` or `frozen` log inside old records (SR-68). `acf check` prints how many files each kind holds.

## Machine checks

- Every code in a Trace column must exist in `problem-space.md`.
- Every R and CQ in the problem space must have at least one SR, or a KL saying why it is not done.
- Every O must have at least one SR or AC; every AS whose Potential Impact is Risk must have at least one AC or KL; every BP must have at least one CO.
- Every R must have a row in the Argument table (S, K ⊢ R).
- SRs may only use PH of type "environment-controlled, shared" or "machine-controlled".
- Every SR and AC must have a check that exists in `checks/`.
- A row whose Trace is "agent chose" is red.
- A slice may hold only R that have "Confirmed by"; its Trace must be a C row (gate 2).
- A closed slice must be green on its own R in Proof 1 and Proof 2.
- The Specification may not mention names from the Design (BC and D codes, technologies). The Design may point to the Specification.
- When the Specification changes, the whole S, K ⊢ R table is rerun; when only the Design changes, only the checks in `checks/` are rerun.
