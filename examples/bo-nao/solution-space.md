# Solution space: bo-nao, a book corpus for agents

Written on 12/12/2026 per `templates/solution-space.md`, from the documents and code of the bo-nao-phan-mem repo (server version 0.6.1). Abbreviations: ADR-n = `docs/adr/`; QS-n = `docs/5-kich-ban-do-duoc.md` (measurable scenarios); L8 = `docs/lat/lat-8-khep-moc-2.md`; L9 = `docs/lat/lat-9-viec-treo.md` (slices 8 and 9). Paths in the Check column are relative to the root of that repo.

This is an example: bo-nao had code before the framework existed, so this part is written backwards from what was built (as-built). For a new project, write the Specification before the code.

The ubiquitous-language prefLabels are the owner's own words and stay in Vietnamese; English names are in altLabel (C-67).

# Specification: the promise at the door

## 1. System requirements

| ID | System requirement | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-1 | Take a query and return the books in the library ranked by match, each with at most 3 matching sections; return no book text | PH-2, PH-3 | R-4, CQ-1 | `tests/lat6/nam_cong_cu.test.ts` |
| SR-2 | Take a query and 1 to 5 books, return the matching passages, each with a citation (book, section, paragraph number) | PH-2, PH-3 | R-1, CQ-2, CQ-3 | `tests/lat6/nam_cong_cu.test.ts` |
| SR-3 | Take a citation and return the verbatim passage there; if the text differs from the stored version, return nothing | PH-3 | R-1, R-2 | `tests/lat2/tra.test.ts` (`test_gr1_ma_bam_khong_khop`) |
| SR-4 | Take a sentence and a citation, return "match" when the sentence lies contiguously and wholly within the passage (after normalizing whitespace and quote marks), "no match" otherwise | PH-6, PH-3 | R-2, CQ-5 | `tests/lat2/doc_va_kiem.test.ts`, `tests/lat9/kiem_nhay.test.ts` |
| SR-5 | When a passage is a table, return all rows and columns; split long tables by row, repeating the header; for figures return the verbatim caption | PH-3 | R-3 | `tests/lat1/goi_nap.test.ts` (`test_br009_*`), `tests/lat1/nap_mot_quyen.test.ts` (`test_adr8_du_bang_hinh_ma`) |
| SR-6 | When a lookup cannot be done (library off, machine failure), report "cannot look up", never an empty result as if the library lacked it | PH-3 | R-5 | `tests/lat6/nam_cong_cu.test.ts` (`test_gr5_tim_moi_postgres_tat`) |
| SR-7 | On the set of 50 questions with a judgment list, at least 80% of questions find the right passage | PH-2, PH-3 | R-4, O-1, CQ-2, CQ-3 | `tests/lat5/es1_ban_3.test.ts`; measured 84% on 09/12/2026 (L8) |

### Argument: S, K ⊢ R

| Requirement | System requirements | Domain knowledge |
|---|---|---|
| R-1 | SR-2, SR-3 | K-2 (the library is too large for the agent to read itself, so there must be a place to look up) |
| R-2 | SR-3, SR-4 | K-1 (the stored text is the original text), K-4 (agents sometimes record wrongly, so there must be a check) |
| R-3 | SR-5 | K-3 (the old conversion loses tables and figures) |
| R-4 | SR-1, SR-7 | K-2, K-5 (without a content index the agent picks the wrong book) |
| R-5 | SR-6 | only half: the machine does not conclude "not there" by itself; see KL-2 |

## 2. Known limitations

| ID | Known limitation | Affects | Trace |
|---|---|---|---|
| KL-1 | The machine does not force agents to send sentences for checking; sentences not sent for checking are outside R-2 | O-2, CQ-5 | owner chose to narrow R-2 instead of adding a hook that forces checking (12/12/2026) |
| KL-2 | An empty result only means "nothing matches those words"; concluding "the library does not have it" is the agent's job after trying other queries (ADR-12 point 3) | R-5, CQ-4 | R-5 not yet stated directly by the owner (problem space section 6) |
| KL-3 | When a table is an image, its text comes from image reading, carries its own label, and is not guaranteed to match word for word | R-2, R-3 | ADR-7 |

## 3. Slices

No slice table: this example was written backward from code that already exists (12/12/2026), so no owner settled slices at gate 2. Slices start with the next change to bo-nao-phan-mem.

# Design: inside the machine

## 4. Architecture characteristics

| ID | Architecture characteristic | Threshold | Trace | Fitness function |
|---|---|---|---|---|
| AC-1 | Text integrity: never return text that differs from the stored hash | 0 times | AS-1, O-2 | `tests/lat2/tra.test.ts` (QS-3, QS-4) |
| AC-2 | Reproducible: converting the same book twice gives the same hash | 100% | AS-2 | `tests/lat1/nap_lai.test.ts` (`test_qs8_*`) |
| AC-3 | Time of one in-book search call | under 30 seconds (minimum), under 5 seconds (desired); measured 09/12/2026: median 2.69 seconds, 95th percentile 4.98 seconds | AS-3, O-1 | QS-6, measured in L8 |
| AC-4 | Library isolation: no book passage leaves the owner's machine except through a keyed call | 0 passages | AS-4 | `tests/lat3/may_chu_mcp.test.ts` (`test_gr4_khong_khoa`) |

## 5. Bounded contexts

| ID | Bounded context | Responsibility | Subdomain | Trace |
|---|---|---|---|---|
| BC-1 | Brain | Index, look up sourced passages, check quotes; does not write answers | SD-1 to SD-5, SD-8 of the bo-nao-phan-mem repo (not yet copied into the problem space, section 10) | SR-1 to SR-7 |

### Ubiquitous language: BC-1

| prefLabel | altLabel | definition | example | Glossary term |
|---|---|---|---|---|
| địa chỉ | address; citation | The triple (document code, section, paragraph number) | `isbn-9780136885979` section 266 paragraph 1 | chỗ trích |
| đoạn | passage | The smallest unit of text with an address and a hash; of type text, table, code block or figure caption | | đoạn nguyên văn |
| đoạn trích ngắn | snippet | At most 50 words around a match, for choosing only; not verbatim | | (none; a meaning of the model only) |

## 6. Decisions

| ID | Context | Options | Decision | Trace | Consequences |
|---|---|---|---|---|---|
| D-1 | Search by meaning or by words | A: vectors, two-stage funnel (ADR-5, ADR-6); B: BM25 plus reranking the top 20 passages | B (ADR-12) | SR-1, SR-2, SR-7 | Simpler; reached 84% on ES-1; no "not there" threshold (KL-2) |
| D-2 | Storing text | A: edit in place; B: store by hash, append only | B (ADR-3, ADR-4) | SR-3, AC-1 | Every return of text checks the hash |
| D-3 | Converting epubs | A: through an existing converter; B: read the XHTML directly, with a layer checking five things before writing | B (ADR-8, ADR-11) | SR-5, AC-2 | Keeps tables, figures, code blocks |
| D-4 | Where lookups run | A: a VPS holding the library (ADR-2); B: look up on the owner's machine, the VPS only forwards calls | B (ADR-13) | AC-4 | When the owner's machine is off, lookups fail (SR-6 reports it correctly) |
| D-5 | Reranking | A: external API; B: a model running on the owner's machine | B (L9) | AC-3, AC-4 | Reranking takes about 85% of call time |

## 7. Design constraints

| ID | Design constraint | Rationale | Trace |
|---|---|---|---|
| CO-1 | Book text stays only on the owner's machine; never sent to an external API | The owner has not answered AS-4 | BP-3 |
| CO-2 | Every call needs a key and is logged | Books are for internal use only | BP-2 |
| CO-3 | Text correctness and hit rate are measured by machine (judgment list, `kiem_doan`), not graded by hand | The owner does not grade by hand | BP-1 |
| CO-4 | Do not lower the SR-7 or AC-1 thresholds to meet a deadline | If time runs out, push the deadline back | BP-4 |

## Where the example does not yet match the template

- The Argument table has no Status column yet (added to the template by D-20); Proof 1 reads it as "no status written".
- Section 3, Slices, is empty: the example predates the gated pipeline (C-68).

- The Check column points to the bo-nao-phan-mem repo, not to this repo's `checks/`; the SR-7 and SR-18 checks here cannot run on it yet.
- ADR-7 still names old tools (`xem_hinh`, `tim_doan`) that ADR-12 replaced; ADR-12 and ADR-13 are still marked "proposed", awaiting the owner.
