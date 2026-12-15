# Assurance Case Framework

A framework for agents to build software that the owner does not need to review. Each vertical slice produces one assurance case made of a claim, an argument and evidence, so that a machine checks it instead of a person.

This is not a design method like DDD. The framework sets the order of work, where each decision is recorded and what checks it. Modeling methods (DDD, ADD…) plug in inside it. See [Positioning and core](#positioning-and-core).

Terms follow [vocabulary.md](vocabulary.md): schema.org first, otherwise an industry standard. Material many people use (this README, templates, vocabulary, examples, check messages) is in English; an owner's own assurance case may be written in the owner's language (C-67).

## Problem

An agent writes the software. The owner does not reread the documents or the code. So on what grounds can anyone trust the software does what the owner wants?

The field calls this software assurance: having enough grounds to trust that software does what it is meant to, without having to trust the people who built it. The usual approach is an assurance case: a chain of argument linking a claim to evidence (Knight, *Fundamentals of Dependable Computing for Software Engineers*, section 12.4). This framework builds one assurance case per vertical slice and lets a machine check the chain:

| Assurance case | In the framework |
|---|---|
| claim | requirement (R), confirmed by the owner |
| context, assumption | domain knowledge (K), verified by the agent |
| argument | the S, K ⊢ R table (Proof 1) |
| evidence | the checks running green (Proof 2) |

The owner touches only the claim. The machine checks the rest.

Templates for both layers are in [acf/templates/](acf/templates/). This repo's own assurance case is in [assurance-case/](assurance-case/). Which requirements already have a check is in [acf/sr-map.toml](acf/sr-map.toml); which slices are open is in the Slices table of [assurance-case/solution-space/specification.md](assurance-case/solution-space/specification.md).

Analysis: [assurance-case/evidence/positioning-and-core.md](assurance-case/evidence/positioning-and-core.md). It covers what kind of framework this is, the core, which box each of the nine steps fills, and open work.

## Overview

The two layers carry DDD's standard names. Documents are written like code: start with one file and split only with a reason. Terms come from existing standards rather than being invented.

| Layer | What it is | Who decides | Source of terms |
|---|---|---|---|
| Problem space | The world, without mentioning software. Contains: Ends, Influencers, Business Policies, domain knowledge, phenomena, requirements, motivating scenarios and competency questions, subdomains | The customer says it, the owner confirms it, the agent records it | Zave and Jackson; OMG BMM; Grüninger and Fox; SKOS, schema.org; DDD |
| Solution space | What you choose to reach the problem space. The Specification is the promise at the door (system requirements, known limitations). The Design is the inside of the machine (architecture characteristics, bounded contexts, decisions, design constraints) | The agent chooses. The owner only answers A/B questions about intent | Zave and Jackson; INCOSE; DDD; ADR |
| Checks | Real cases, characteristics and conventions written as tests a machine runs | The machine | |

The relation between the two layers (Zave and Jackson 1997) consists of two proofs:
- **Proof 1: S, K ⊢ R.** The promise at the door (S, the Specification part of the solution space) plus the laws of the environment (K) must be enough for the requirements (R) to hold. Proof 1 does not need to know the inside of the machine.
- **Proof 2: the software satisfies S.** These are the checks. Proof 2 does not need to know what the customer wants.

The promise at the door is the seam. While it stays still, the design can change (each change a recorded decision, SR-44) and Proof 1 stays intact.

## Positioning and core

Settled by the owner on 12/12/2026 (C-50, C-51).

**Positioning.** The Assurance Case Framework is a process and assurance framework, not a design method.
- It sets the order of work, where each decision is recorded and what checks it.
- It contains SDD: the Specification is written before the code (steps 4 to 9).
- Design methods (DDD, ADD…) plug in inside it. Millett lists "DDD is a framework" among common misconceptions; DDD is a development philosophy (`isbn-9781118714706` section 35–37).
- What neither SDD nor DDD has: the problem space comes before the Specification, and two proofs replace a human reviewer.

![Which axes the framework sits on](figures/three-axes.svg)

**Where SDD sits.** Spec-driven development (SDD) is "a software engineering approach where a spec is the primary artifact from which the implementation flows" (Enterprise Agentic Engineering, `oreilly-0642572344306` section 17 paragraph 1). SDD answers one question: does the code do what the spec says? The framework keeps that answer and adds two questions SDD leaves open: is the spec enough to reach R (Proof 1), and who may change R (the owner only).

| Part of the work | Does SDD cover it | What the framework adds |
|---|---|---|
| Problem space (steps 1–3) | No: SDD starts from the spec | The problem is written before any spec; the owner confirms R |
| Cutting work into slices | Partly: BMAD's "create-epics-and-stories workflow applies vertical slicing" (`isbn-9781808086076` section 81 paragraph 1) | Each slice must close its own argument S, K ⊢ R |
| Specification (step 4) | Yes, this is SDD's core | Each SR traces to an R; the Specification says nothing about the inside of the machine |
| Is the spec right (steps 5–6) | No: SDD takes the spec as given | Proof 1 checks S, K ⊢ R; a cold read checks that a fresh agent reads the spec as meant. "Agents can help form and test models, but they cannot decide whether those are the right models." (`oreilly-0642572344306` section 16 paragraph 4) |
| Code meets spec (steps 7–9) | Yes: "Creating tests before implementation is what ensures the code delivered by the agent matches what the customer expects" (`isbn-9781808086076` section 81 paragraph 2) | Tests are committed red before code; mutation testing checks the tests catch faults |
| Who may change what | No | Locked files, the guard, quadrant ④ choices |

So an SDD tool (BMAD or another) can stay in use for writing specs and code: the framework only needs to read the SRs and run the checks. SDD is pluggable, like the design methods.

**Core.** The part without which it is no longer this framework.

![Core of the Assurance Case Framework](figures/core-rings.svg)

| Ring | Contains | What happens if removed or replaced |
|---|---|---|
| Core | The assurance case of each slice, plus the rule that only the owner may change a claim | It is no longer this framework |
| Frame | Three columns, one-way trace, the who-edits-what table, the nine-step lifecycle | The core still holds in spirit, but the machine cannot check it: a human reviewer is needed again |
| Pluggable | DDD/ADD, SDD, BMM and SKOS terms, markdown, check tools | Replace with something of the same kind; it is still this framework |

## Definition of done

Zave and Jackson (section 6.3) give five conditions for requirements engineering to be complete: the specification can be handed to a build team with no further information. Applied to the framework:

| Zave and Jackson's condition | In the framework | Who does it |
|---|---|---|
| 1. Every R is confirmed by the owner | "Confirmed by" column in Requirements | the owner, once |
| 2. Every K is verified against the environment | "Verified by" column in Domain knowledge | the agent looks it up or measures it |
| 3. S uses only phenomena the software sees, does not constrain the environment, does not speak about the future | "Phenomena" column in System requirements | the machine |
| 4. S, K ⊢ R can be proven | The S, K ⊢ R table and the checks | the machine |
| 5. S and K are consistent | Checks run on real data | the machine |

Only condition 1 needs the owner. The other four are work for the agent and the machine. The Cold read step is how the "no further information" part is checked.

## Who edits what

According to Dorst and Cross, building a solution reveals surprises about the problem. This table decides where each surprise goes, so the owner only answers questions instead of reviewing documents.

| Part | Who may edit | After editing |
|---|---|---|
| Ends, Requirements, Business Policies, prefLabel in the Glossary | Only the owner decides; the agent writes the owner's words from chat into the statement ledger, and the pull request merges once a review passes and the checks pass (the owner can revert it; C-151) | Rerun Proof 1 |
| Assessment (`requirements.md`) | The agent proposes via a PR, the owner approves (C-42) | Check there is an AC or KL |
| Domain knowledge, Phenomena, Influencers | The agent adds, with evidence and who verified it | Rerun Proof 1 |
| altLabel in the Glossary | The agent adds, with a source | Nothing to rerun |
| Specification (the promise at the door) | The agent writes; a changed SR points to the owner's C choice (SR-21, C-52) | Rerun Proof 1 and Proof 2 |
| Design (inside the machine) | The agent, one decision row each with options, a source and how it is kept (SR-44); an old decision is superseded, never overwritten (SR-46); a trade-off between architecture characteristics is the owner's (gate 2) | Rerun Proof 2 |
| `choices.md` | Only the owner decides; the agent writes the row, which points to the owner's words in the statement ledger (SR-49) | Check every design constraint has a rationale |
| Statement ledger (`stakeholder-statements.md`) | The agent copies what was said word for word; rows are only added (SR-48) | Rerun Proof 1 |

When the agent meets a surprise:

1. Ask: which area does this belong to?
2. **If it changes what the owner wants** (R, Ends, BP, a risk to accept, or a K the argument needs but which is false): the agent does not fix it alone. The agent records it under Unknowns with an A/B question, then asks.
3. **If it is a fact about the world:** the agent verifies or measures it, adds it to K or PH with evidence, then reruns Proof 1.
4. **If it is only about how the inside works:** the agent edits the Design, then reruns Proof 2.

The owner is involved only in step 2.

## Choices: four quadrants

Settled by the owner on 12/12/2026 (C-52, C-54). Source of the idea: the owner's own document on a four-quadrant model of decisions when working with agents. Two axes: public or private, fact or choice. The framework proves the claim is met; the four quadrants protect the claim itself, so the agent does not fill a private choice (④) with common practice (①).

| Quadrant | Recorded in | Source | Who edits |
|---|---|---|---|
| ① public fact | K | A passage address in the reference corpus, verified with `kiem_doan` | The agent, with evidence |
| ② public choice | Design or ADR | A source passage in the reference corpus | The agent |
| ③ private fact | K or PH | "Owner said, date…" (the project assurance case) | Given by the owner |
| ④ private choice | R, BP, Objective, Risk, `choices.md` | A C row | Only the owner; the agent offers options with trade-offs (C-34) |

The fact/choice axis matches Zave and Jackson's indicative (K) and optative (R) statements.

**Public or private (C-54, C-64).** An unknown is public when the reference corpus has a source passage for it. Otherwise it is treated as private and the owner is asked; if the corpus is known to be missing the book, record "corpus gap".

**Boundary between ② and ④.** A public choice that changes the Specification, or touches a row in the problem space (budget, risk, plan, taste), moves to quadrant ④.

Two tests for placing a rule:
1. "Would the rule still hold if the work were done with a notebook and a ballpoint pen?" If so, it belongs to the problem space.
2. "Can the customer see it?" If so, it belongs to the Specification; if not, to the Design.

The project's assurance case (③, `problem-space/`, `choices.md`) is the project corpus: `acf` reads the repo's assurance case directly, and lookups and quote checks run in CI, separate from the reference corpus (C-53, C-64, C-65, C-66). The agent looks things up in the dossier and in the books the same way; which corpus a hit comes from tells at once whether it is private or public. Commands: `acf project read <code>`, `acf project search "<words>"`, `acf project verify <file#code> "<quote>"` (SR-22, C-137). To quote the owner, write the sentence in double quotes followed by its address, for example "K ô ③ không có hạn" (choices.md#C-59), which says a quadrant ③ K has no expiry; CI checks the quote matches word for word (SR-23).

## Early solution ideas

Owners often have solution ideas early, before the problem space is done (Wiegers, *More About Software Requirements*, `oreilly-0735622671` section 126). The framework does not push those ideas aside:

1. `choices.md` takes the owner's choices at any step. Each row is a `schema:ChooseAction`.
2. Each choice has two columns:
   - **Type:** Goal, Business Policy, design constraint, or suggestion.
   - **Rationale:** the row the choice traces back to.
3. If a choice is on the solution side, the agent asks "why" until it reaches a row in the problem space. Anything new that comes out while asking is added to the problem space (INCOSE, `isbn-9781394152742` section 104).
4. The machine flags every design constraint without a rationale.

## Four topics across three columns

![Four topics across three columns, with the step that fills each cell](figures/four-topics-three-columns.svg)

The figure is the table once fully filled, using the bo-nao project as the example. Each cell records which lifecycle step fills it:
- this figure says which compartment holds what;
- the figure in the Lifecycle section says the order of filling.

The two figures share three columns with different rows, like a class diagram and a sequence diagram of the same system.

Business domain, requirements, architecture characteristics and DDD are not four steps. Three of the four topics have one half in each layer.

| Topic | Problem space | Specification | Design |
|---|---|---|---|
| Business domain | Domain knowledge, Requirements | none | none |
| Requirements | Requirements, Competency questions | System requirements | code that implements them |
| Architecture characteristics | Objective, Assessment (risk), Business Policy | Characteristics the customer sees, with thresholds | Internal architecture characteristics, Design constraints |
| DDD | Subdomains | Terms that pass through the door | Bounded contexts, ubiquitous language |

DDD books merge the Specification and the Design into one "solution space". The three-level split above already exists: Sommerville splits requirements into user requirements, system requirements and design specifications, matching acceptance testing, integration testing and unit tests (Laplante, *Requirements Engineering for Software and Systems*, chapter 1).

There are two kinds of order:
- **Time:** it cycles. Building the solution can reveal new facts about the problem; editing the problem space then is normal (Rozanski and Woods, the Three Peaks model).
- **Trace (why):** one way. Each row in the solution space points to a row in the problem space, never the reverse. The machine checks this.

The pair of names problem space and solution space comes from design research: the co-evolution model of Maher et al. (1996), tested by Dorst and Cross (2001) by observing nine designers. The two spaces evolve together and exchange information back and forth; the goal is a matching problem–solution pair. Dorst and Cross treat surprises as what drives reframing the problem. DDD borrowed the pair of names later.

The four-topic table and the separation of the two kinds of order are an inference combining the sources below. No book says exactly this.

## Installation

The `acf` command does the framework's checks in your own project (R-7; SR-25 to SR-32).

Prebuilt file, no Rust needed: download the archive for your platform from GitHub Releases (`acf-x86_64-pc-windows-msvc.tar.gz`, `acf-aarch64-apple-darwin.tar.gz`, or `acf-x86_64-unknown-linux-musl.tar.gz`), extract `acf`, and put it on your `PATH` (SR-32).

Other platforms, with Rust:

```
cargo install --git https://github.com/quangman2211/assurance-case-framework --tag v0.8.0 acf --bin acf
```

Then, in your project:

| Command | What it does |
|---|---|
| `acf init` | Writes an empty assurance case from the templates into `assurance-case/` (`choices.md`, `problem-space/`, `solution-space/`) and an `acf.toml` that points to it (SR-26, SR-50) |
| `acf check` | Runs Proof 1 and the assurance case rules; exit code 1 when something blocks (SR-27, SR-29). In a git repository it reads the files git tracks plus untracked files that `.gitignore` does not exclude |
| `acf check --base main` | Also checks that owner files changed only with a `Choice: C-n` line in some commit (SR-31) |
| `acf check --mutants <file>` | Also reads the surviving mutants of one mutation testing run: each one not explained in the `mutants_explained` file is red (SR-11, C-138) |
| `acf check --cold-read <log.jsonl>` | Also reads the log of a cold read session: each read outside the `cold_read_allow` list is reported, without blocking (SR-15, C-139) |
| `acf guard install <owner account>` | Writes `.github/CODEOWNERS` (locks `acf.toml`, `.github/`, the files in `locked_files` and the reference folder; the owner's own files are not locked) and a CI workflow, each only when it is missing (a file that exists is kept and named), and prints the branch protection command for the main branch, for the owner to run; when acf cannot tell the main branch it writes `<main branch>` for the owner to fill in. A file it cannot write is named and the command exits 2 without the protection command (SR-30) |
| `acf rights show <SR-n\|path>` | Says who decides: whether the agent fixes it or asks the owner, and which protected item is touched (decision rights, SR-5) |
| `acf trace show <R-n>` | Lists the assurance case rows, checks and files that trace to a requirement (SR-5, SR-8) |
| `acf project search\|read\|verify` | Looks up the project corpus: search rows, read one row by code, check a quote word for word (SR-22) |
| `acf docs prompt` / `acf docs report <file>` | Prints the fixed brief for a fresh agent session to cold-read README.md, AGENTS.md and CLAUDE.md (those that exist); then reads its report and counts stale sentences (SR-33) |
| `acf mutants files` | Lists the files that implement system requirements, one per line, for any mutation testing tool (SR-11) |
| `acf status` | Prints where the work stands, one line per item with its place: the open slice, planned slices by order, SRs with no check yet, Unknowns waiting for the owner (quadrant ④), open parallel changes (SR-55) |
| `acf gate` | Says which gate the open slice is at and what it still lacks (an R not confirmed, a Trace with no C row, an SR with no check); when gate 3 is ready, prints the question for the owner with three fixed options; exit code 1 while something is missing (SR-56) |
| `acf slice show <SL-n>` | Prints one slice: its status, order and trace, then for each of its requirements the SRs that trace to it and whether each has a check (SR-57) |
| `acf new <kind>` | Prints the next free code of a kind of row (`C`, `ST`, `K`, `KL`, `SR`, `D`, `SL`…), where the highest one sits, and an empty row with the columns of its table; writes no file (SR-58) |
| `acf debt record` | For a project that already has code: writes every finding `acf check` reports today into `acf-debt.txt`. Listed findings no longer block a merge, new ones do, and lines may only be removed. Files that trace to no R are listed too, as the part not yet adopted: a pull request that changes one of them must trace it to an R first (SR-59) |
| `acf debt plan` | Groups the files not yet adopted into clusters (folders, two levels deep) and orders them by how often git history changed them plus how many other files of the same kind name them, so busy and widely used code is adopted first; each cluster becomes one slice (SR-60) |
| `acf import report <dir>` | For a project that kept its records in another format: counts the table rows in the Markdown files of `<dir>` whose first cell is a code (`BR-12`, `UC-3`…), by kind, and says where each kind of the earlier framework goes in the new assurance case (a kind that becomes the owner's rule or choice waits for the owner); reads only (SR-61) |
| `acf survey` | For a project that already has files: one line per folder (two levels deep) with its file count, a proposed kind and the sign behind it (`assurance-case`, `project`, `generated`, `abandoned` with a proposal to delete it, `frozen`, or `ask the owner`); a text file whose every commit only added lines at its end gets its own `append-only` line, and a non-empty root folder git ignores is `git-ignored`. Without `acf.toml`, files at the root are `project`, not the assurance case. Write the machine-checked kinds in the File kinds table; reads only (SR-64, C-150) |

Optional `acf.toml` at the project root (SR-29):

```
dossier = "."
sr_map = "checks/sr-map.toml"
public_names = "public-names.txt"
owner_files = ["choices.md", "problem-space/requirements.md"]
locked_files = ["checks/mutants.toml"]
require_trace = true
mutants_explained = "checks/mutants.toml"
cold_read_allow = "checks/cold-read-allow.txt"
legacy_records = ["docs"]
```

`require_trace = true` turns on SR-7: every file must trace back to an R or a Goal. Without the key, SR-7 does not run.

`sr_change_needs_choice = true` turns on SR-71: with `acf check --base`, a system requirement (SR row of the Specification) that is removed, or whose rule text changes, is red unless a commit has a `Choice: C-n` line for an owner's choice that names that SR. Adding an SR or changing its other columns needs nothing. For a framework or tool whose SRs are the rules other projects rely on (C-154).

`legacy_records` names the folders of records kept from before the project used this framework. With `acf check --base`, a line added there is red: new rows go into the assurance case, and an old row may only be deleted or turned into a pointer such as `moved to BP-3` (SR-62, C-149).

A folder of an append-only log (a journal that only gains lines at its end) is declared in the File kinds table of the Design (`| docs/log/ | append-only | … |`), not in `acf.toml`. With `acf check --base`, a changed, deleted or inserted line in it is red, and it is exempt from `legacy_records` (SR-63, C-150), unless a branch declares an old record a log and appends to it in the same go: a file must already have been a log at the branch point (only ever appended to) to be exempt, so a new log inside old records is declared in one pull request and written in the next. A `frozen` path (`| docs/old-log.md | frozen | … |`) never changes: with `acf check --base`, any change under it is red, and so is taking the kind away; a log may go from `append-only` to `frozen`, not back (SR-65). A `generated` path holds files a tool made: each must say `@generated` or `do not edit` at its start, and they need not trace to an R; with `acf check --base`, a file that already existed without the mark is red. A `git-ignored` path must be ignored by a `.gitignore` file of the repo (not by a machine's own exclude files) with no tracked file under it. An `abandoned` path must not be named by any other file; `acf check` then proposes deleting it, and it stays counted as not adopted until it is gone (SR-67). Any other kind is red, and `acf check` prints the number of files of each kind (SR-66). Old records (`legacy_records`) and the reference folder (`references`) are kinds the owner confirms in `acf.toml`; a row of the File kinds table that overlaps one of them is red, since a folder has one kind, except an `append-only` or `frozen` log inside old records (SR-68).

`acf guard approval <owner>/<repo> <pull request>` (SR-69, C-153) reads a pull request through the GitHub API (`gh api`, with `GH_TOKEN`) and sorts each changed file of the trust root (`acf.toml`, `.github/`, `acf/guard/`, CODEOWNERS, `locked_files`). Three kinds of change leave the checks as they are: only adding paths to `locked_files`, only changing `version` in `[package]` of `acf/Cargo.toml`, and only moving a `uses: quangman2211/assurance-case-framework@<SHA> # vX.Y.Z` pin up to a newer release whose tag points at that SHA on the main branch of ACF. Any other change needs the owner: the command is red (exit 1) until the account that owns `acf.toml` in CODEOWNERS of the default branch approves the head commit. API errors exit 2, and so does a pull request whose file list the API cuts short (over 3000 files). An optional third argument is the head SHA the workflow saw; a different head exits 2. Run it from a `pull_request_target` workflow, which takes the workflow from the default branch and does not check out the pull request.

`acf guard audit <owner>/<repo> --since <YYYY-MM-DD>` (SR-70) is run after merge, outside the scanned repo (for example on a schedule by the coordinating session), and only reads through the API. It lists each pull request merged into the default branch since that day that changed the trust root without the owner's approval on its head commit, each one whose latest `pull_request_target` run of `.github/workflows/acf-approval.yml` on its head is not green or missing, and each push to the default branch that was not a pull request merge, read from the branch's activity history (whose times GitHub sets, not the pusher): a force push or a branch creation or deletion is listed itself, and each pushed commit that touches the trust root is listed. Anything listed exits 1; nothing exits 0; an API error exits 2. Where branch protection cannot be turned on (a private repo on GitHub Free), this is how a merge that skipped the check is found: after the fact, not before.

In CI, as a GitHub Action (SR-31):

```
- uses: actions/checkout@v4
  with:
    fetch-depth: 0
- uses: quangman2211/assurance-case-framework@v0.8.0
```

The merge gate keeps the owner's rights only if the agent works under its own account, not the owner's (KL-24).

Instructions for your agent go in `AGENTS.md` at the project root, the open format most coding agents read (C-148). Claude Code reads `CLAUDE.md` instead, so make that file a single line, `@AGENTS.md`, which imports it. The checks above do not depend on which agent writes the code; only `acf check --cold-read` reads Claude Code session logs so far (KL-1).

## Project layout

```
project/
  acf.toml             where the assurance case is (key `dossier`), and which rules run (SR-29)
  assurance-case/      the assurance case (C-107, C-108)
    problem-space.md     one file until it must be split; when split, a folder:
      requirements.md      the part the owner changes (Ends, BP, R, Scope, Glossary, Assessments)
      domain-knowledge.md  the part the agent adds (K, PH, scenarios, Unknowns)
      stakeholder-statements.md  what the owner and others said, word for word; rows only added
    solution-space.md    one file until it must be split; when split, a folder:
      specification.md
      design.md
    choices.md           the owner's choices; only the owner edits
  checks/              checks: real cases, characteristics, conventions
  src/
```

`acf init` writes this layout (SR-50). A project whose assurance case sits at the root, without `acf.toml`, is still read there (SR-29).

History (who asked what, which round, why something changed) lives in git, not in the documents.

## Splitting files

Like splitting modules in code.

1. One file until there is a reason to split.
2. In the solution space: split when a term carries two meanings. Each meaning is a bounded context, and each context gets one file with its own ubiquitous language: `solution-space/<context>.md`.
3. In both layers: split when a section becomes complex enough to have its own sub-terms. The main file keeps a one-line summary and a link.
4. Do not split by document type (terms in one place, decisions in another, features in a third), because one concept would be scattered across many places.
5. Split when two parts of a file have different editors, or are handed out to be read separately. CODEOWNERS locks by file, and agents read by file: told "read only section X", an agent can still read the rest. File boundaries must match edit-permission boundaries and reading boundaries.

## Terminology rules

1. Keywords, section headings and column names use the prefLabel in [vocabulary.md](vocabulary.md). Order of preference: schema.org → industry standard (BMM, GSN, Zave and Jackson, INCOSE, DDD, IEEE 29148…) → coined. Coined terms must be marked "coined".
2. Material many people use is written in English; an owner's assurance case may be written in the owner's language, with names in that language recorded as altLabel (C-67).
3. Each term is recorded per SKOS (prefLabel, altLabel, definition, example, source), corresponding to `schema:DefinedTerm`.
4. The Glossary in the problem space is the customer's words. The ubiquitous language in the solution space is the meaning inside the model: one table per bounded context, each term pointing to its root word in the problem space. When a project has a single bounded context, its ubiquitous language is the Glossary itself, and module names come from Glossary prefLabels (C-131).

## Lifecycle

![The nine lifecycle steps placed on the two spaces](figures/lifecycle-two-spaces.svg)

The figure places the nine steps on three columns: problem space, Specification (the promise at the door) and Design (inside the machine). The column says where a step writes. The top-to-bottom order says when it happens.

| Step | Who | What | Writes to |
|---|---|---|---|
| 1. Tell | Owner | Tells the problem; answers once about data sources, scope and phenomena that need permissions, accounts or manual work | |
| 2. Problem space | Agent | Writes per `templates/problem-space.md`: scenarios, competency questions, R, K, phenomena, terms | `problem-space.md` |
| 3. Confirm | Owner | Confirms R, settles risks, answers the A/B questions in Unknowns | `problem-space.md`, `choices.md` |
| 4. Specification | Agent | Writes the Specification part of `templates/solution-space.md`: system requirements, the S, K ⊢ R table, known limitations | Specification part of `solution-space.md` |
| 5. Proof 1 | Machine | Checks that each R has enough promises plus K | |
| 6. Cold read | New agent | Reads both layers, touches real data, then raises only what changes an outcome in the problem space. Conventions do not go into the documents; they become checks. **Done when** each point has a status: fixed; recorded under Unknowns (with a code and an owner); or recorded as a KL. A point that makes a "pass" row wrong or changes what blocks a merge must be fixed. **When fixing:** fix as little as possible, add no new SR or rule unless the owner has just chosen it; a new session rereads only what just changed (C-44) | `drafts/` |
| 7. Red checks | Agent | Writes the Proof 1 checks first (C-44). Then writes competency questions, promises and characteristics as checks before any code exists. A red check means stop, not edit the test. Red checks live on the branch and merge together with the code once green and the review passes (SR-1, C-151) | `checks/` |
| 8. Design and code | Agent | Writes the Design (architecture characteristics, bounded contexts, decisions, design constraints), then the code | Design part of `solution-space.md`, `src/` |
| 9. Proof 2 | Machine | The checks run green | |

Three loops back, all to the problem space:
- **From step 5, the chain breaks:** an R lacks a link, or needs a K that is false. The agent records it under Unknowns and asks the owner (see Who edits what).
- **From step 6, still ambiguous:** the agent clarifies the problem space.

**When to ask the owner (C-45, per BP-3, BP-4):** before asking, the agent examines each point. Changing anything BP-1 lists always means asking, even if it can be inferred. Recording verbatim something the owner already chose (with a C row) does not count as changing it. Outside those two cases: if it can be inferred from existing R, BP, K or C rows, the agent fixes it and cites the code as grounds; if it is about how the inside works (quadrant ②), the agent decides and records it in the Design. When two existing rows conflict and it cannot be inferred which wins, ask.
- **From step 8, a surprise about the world:** the agent adds a K with evidence and reruns Proof 1. If the surprise is only about how the inside works, edit the Design without going back.

### Gates and slices

Settled by the owner on 12/12/2026 (C-68, C-69). The nine steps run in two tiers. Steps 1–3 run once per product and are reopened only on a surprise. Steps 4–9 run once per vertical slice. The owner does not decide square by square: the agent prepares, and the owner settles everything waiting at a gate in one set of A/B questions.

![Gated pipeline: three gates and the slice loop](figures/gated-pipeline.svg)

| Gate | When | The owner settles | Recorded in |
|---|---|---|---|
| 1. The problem | After the agent writes the problem space (step 3 is this gate) | Goal, Objective, R, CQ, subdomain types (core, supporting, generic), the most important architecture characteristics and their thresholds | problem space, `choices.md` |
| 2. The plan | After the agent prepares a story map | Which slices, which R and CQ each holds, their order; the architecture quantum when it trades cost or operations | Slices section of the Specification, `choices.md` |
| 3. End of slice | When a slice is green | Next slice, change the plan, or stop | `choices.md` |

Between gates the agent works alone on quadrant ② decisions. A surprise that touches something already settled goes to Unknowns as quadrant ④ and back to its gate; the agent does not edit it.

**Where each split lives.** Subdomains belong to the problem space: they are how the business divides its work. A slice belongs to the Specification: it is the promise of which R ship this time. Architecture quantum, architecture style, bounded contexts and modules belong to the Design. A Design decision that trades one characteristic against another traces to a C row.

**How the agent cuts slices** (method, quadrant ②):
1. **Backbone.** Lay the R along the business flow with a story map, which "provides visual cues for the operational sequence in which stories are executed and the implementation sequence in which stories will be developed" (*The Agile Guide to Business Analysis and Planning*, `isbn-9780134191164` section 404 paragraph 1).
2. **Thinnest slice end to end.** "Create one story to implement a fast, low-cost version of the process, focusing on its endpoints and using one or two thin scenarios." (same book, section 461 paragraph 1). The first slice is this one: one R and a few CQ.
3. **Split what is still large** with the splitting patterns in the same section: business rules, scenarios (happy path first), data, NFRs (function first, thresholds after), user goals, roles, integrations, and a spike for uncertainty.
4. **Close the argument.** A slice is valid only when its S, K ⊢ R closes inside it: every K its R need exists (looked up or measured) in this slice or an earlier one. This rule is the framework's own (C-51: one assurance case per slice); plain agile slicing does not need it.
5. **Order.** Cohn: "There are four primary factors to be considered when prioritizing." They are value, cost, learning and risk reduced, and "The high-value, high-risk features should be developed first." (*Agile Estimating and Planning*, `isbn-9780137126347` section 111 paragraph 1, section 106 paragraph 5). Value comes from the Goals and core subdomains; risk from Unknowns and unchecked K. When value and risk pull apart, the owner chooses at gate 2.

A slice closes only when Proof 1 and Proof 2 are green on its own R.

The owner's choices can arrive at any step. They are then handled as in Early solution ideas.

**Four-quadrant gate at steps 1, 2, 4, 6, 8 (C-52, C-54).** On meeting an unknown, the agent looks it up in the project corpus first (if the owner has already said or settled it, use that and do not ask again), then in the reference corpus:
- the reference corpus has a source passage: the thing is public. A fact is looked up and recorded as a quadrant ① K (SR-19); a choice is decided by the agent and recorded in the Design (quadrant ②);
- the reference corpus has none: the thing is private. The agent records an Unknowns row with quadrant ③ or ④ and the reason (SR-20), then asks the owner. For ④ the agent offers options with trade-offs, with the recommendation recorded separately (C-34);
- a public choice that changes the Specification moves to quadrant ④ (SR-21 flags an SR change without a C row).

![The lifecycle combined with the four-quadrant model and the corpora](figures/lifecycle-four-quadrants.svg)

Time zigzags and cycles between the two parts, but trace goes one way only: each row on the right points to a row on the left. So when the problem space changes, the machine can point out the affected rows of the solution space.

## Sources

The sources below were read verbatim through the reference corpus on 11/12/2026, from books that quote them:

| Concept | Address |
|---|---|
| Zave and Jackson, Four dark corners | `isbn-9781000593815` section 45 |
| OMG Business Motivation Model | `isbn-9781567262988` section 59 |
| Competency questions, scope (quoted in a book; for Grüninger and Fox's original see `sources.md`) | `oreilly-0642572308322` section 57, 58 |
| SKOS, vocabulary reuse | `isbn-9798868818233` section 84 |
| Problem space, solution space | `isbn-9781118714706` section 27 |
| Design input, design output, "the line" | `isbn-9781394152742` section 104 |
| Three Peaks | `isbn-9780132906135` section 81 |
| Problem–solution co-evolution in software design | `isbn-9781466501096` section 40, 42, 43 |
| Sommerville's three levels of requirements | `isbn-9781000593815` section 23 |
| Assurance case: claim, argument, evidence | `isbn-9781439862551` section 226, 229 |
| Early solution ideas, rationale | `oreilly-0735622671` section 126; `isbn-9781394152742` section 104 |
| schema.org (`ChooseAction`, `Recommendation`, `DefinedTerm`, `isBasedOn`) | https://schema.org/ChooseAction: "The act of expressing a preference from a set of options or a large or unbounded set of choices/options."; https://schema.org/Recommendation: "Recommendation is a type of Review that suggests or proposes something as the best option or best course of action."; https://schema.org/DefinedTerm: "A word, name, acronym, phrase, etc. with a formal definition."; https://schema.org/isBasedOn: "A resource from which this work is derived or from which it is a modification or adaptation."; looked up on 11/12/2026 |

Originals downloaded and read on 11/12/2026: see `sources.md`.
