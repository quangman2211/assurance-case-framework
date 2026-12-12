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

Each requirement must show which SRs, together with which facts K, make it hold.

| Requirement | System requirements | Domain knowledge |
|---|---|---|
| R-1 | SR-… | K-… |

## 2. Known limitations

What this solution does not promise, known in advance. An R that cannot be proven (no true K, or it would need to constrain the environment) is recorded here and the owner is asked; it is not silently dropped.

| ID | Known limitation | Affects | Trace |
|---|---|---|---|
| KL-1 | | CQ-…, O-… | owner chose / later |

# Design: inside the machine

## 3. Architecture characteristics

Qualities to keep, each with a threshold and a measurement the machine can run. Characteristics the customer sees at the door (correctness, response time) are written as SRs in the Specification; here go the internal ones (easy to change, easy to replace, which machines it runs on). Terms: architecture characteristic; the measurement is a fitness function.

| ID | Architecture characteristic | Threshold | Trace | Fitness function |
|---|---|---|---|---|
| AC-1 | | | O-…, AS-… | `checks/…` |

## 4. Bounded contexts

Model boundaries. Split off a new context when a term takes on a different meaning. Terms: DDD (solution space).

| ID | Bounded context | Responsibility | Subdomain | Trace |
|---|---|---|---|---|
| BC-1 | | | SD-… | |

### Ubiquitous language: BC-1

Terms follow SKOS. Unlike the Glossary in the problem space, this is the meaning inside the model, which may be narrower than the customer's words.

| prefLabel | altLabel | definition | example | Glossary term |
|---|---|---|---|---|
| | | | | |

## 5. Decisions

Architecture and technology decisions. Each decision records the options considered. Terms: ADR.

These are public choices (quadrant ②, C-52): the agent decides on its own, but the options and their trade-offs must have a source in the reference corpus (C-54, C-66). The Sources for options column records passage addresses (`isbn-…` section N). If no source can be found, the choice is private: turn it into a ④ row under Unknowns and ask the owner.

| ID | Context | Options | Sources for options | Decision | Trace | Consequences |
|---|---|---|---|---|---|---|
| D-1 | | A; B | | | | |

## 6. Design constraints

Places where the how must be stated. Each row needs a rationale. Terms: INCOSE (implementation requirement treated as constraint).

| ID | Design constraint | Rationale | Trace |
|---|---|---|---|
| CO-1 | | | BP-… |

## Machine checks

- Every code in a Trace column must exist in `problem-space.md`.
- Every R and CQ in the problem space must have at least one SR, or a KL saying why it is not done.
- Every O must have at least one SR or AC; every AS whose Potential Impact is Risk must have at least one AC or KL; every BP must have at least one CO.
- Every R must have a row in the Argument table (S, K ⊢ R).
- SRs may only use PH of type "environment-controlled, shared" or "machine-controlled".
- Every SR and AC must have a check that exists in `checks/`.
- A row whose Trace is "agent chose" is red.
- The Specification may not mention names from the Design (BC and D codes, technologies). The Design may point to the Specification.
- When the Specification changes, the whole S, K ⊢ R table is rerun; when only the Design changes, only the checks in `checks/` are rerun.
