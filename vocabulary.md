# Vocabulary

The framework's terms. Every section heading, column name, file name and keyword in the framework uses the **prefLabel** given here. Material many people use (README, templates, this file, examples, check messages) is written in English; the owner's own assurance case may be written in the owner's language, with `altLabel` giving the name in that language (C-67). Standard terms let outsiders understand the framework (G-2); naming rules follow C-12.

## Rules for choosing terms

1. **schema.org first.** If a type or property has exactly the right meaning, use it and record it in the `schema.org` column.
2. **Otherwise take an industry standard**, in this order: OMG BMM, GSN and assurance cases, Zave and Jackson, Grüninger and Fox, INCOSE, DDD, ADR, SKOS, PROV-O.
3. **If no standard has it, coin a term.** Write "coined" in the Source column.
4. If schema.org has the same word with a different meaning, mark it "≠" and do not use it. For example `schema:Claim` is a published statement of fact, not something to be proven.
5. Every term has all the SKOS fields: `prefLabel`, `altLabel`, `definition`, source. Examples (`example`) go in the templates.

Codes (G, R, K…) stay the same in every language.

## Assurance case

| prefLabel | Code | schema.org | altLabel (vi) | definition | Source |
|---|---|---|---|---|---|
| assurance case | | none | hồ sơ đảm bảo | A chain of argument linking what must be proven to evidence, enough to trust that the system does what it is meant to | Knight, `isbn-9781439862551` section 226, 229 |. Its files sit in one folder; `acf.toml` and the code call that folder `dossier` (hiddenLabel, C-143)
| claim | | ≠ `schema:Claim` | điều cần chứng minh | What an assurance case must prove. In the framework: an R | Knight, as above; GSN calls it Goal |
| argument | | none | lập luận | How a claim follows from sub-claims and evidence. In the framework: the S, K ⊢ R table | Knight, as above; GSN calls it Strategy |
| evidence | | none | bằng chứng | What supports a claim. In the framework: a check that runs green | Knight, as above; GSN calls it Solution |
| confidence argument | | none | lập luận về độ tin | A separate branch of argument showing the evidence is enough to trust the claim. In the framework: mutation score, cold read | Hawkins 2011, via `isbn-9780133416169` section 27 |
| assurance deficit | | none | chỗ hở của bảo đảm | A place without convincing evidence, so the argument cannot be fully trusted yet | as above |
| mutation testing | | none | kiểm bằng đột biến | Deliberately plant small faults in the code; if the tests do not go red, they are weak. Mutation score is the share of planted faults caught | Aniche, `isbn-9781633439931` section 98 |
| equivalent mutant | | none | mutant tương đương | A mutant that changes the code without changing behavior, so no test can kill it | `isbn-9780128151228` section 112; Aniche, `isbn-9781633439931` section 98 |
| re-verification | | none | kiểm lại | Checking a K again when the world changes, so the assurance case stays valid | DEOS, `isbn-9781498736282` section 30; the name is coined |
| testing in production | | none | kiểm khi chạy thật | Testing across three stages: deploy, release, post release | Sridharan, `isbn-9781492033431` section 12 |
| vertical slice | SL | none | lát | A piece of work cut vertically from requirement to code, producing exactly one assurance case | *Being Agile*, `isbn-9780133375640` section 115; *Agile Guide to Business Analysis*, `isbn-9780134191164` section 96 |
| story map | | none | bản đồ story | A chart that lays the R along the business flow and shows the order slices are built in; the agent proposes slices from it at gate 2 | Patton, via *The Agile Guide to Business Analysis and Planning*, `isbn-9780134191164` section 404 |
| Proof 1 | | none | chứng minh 1 | Checks S, K ⊢ R: the promise at the door plus the laws of the environment are enough for R to hold | coined; the relation "Env, Spec ⊨ Req" after Jackson, `isbn-9780128019573` section 40 |
| Proof 2 | | none | chứng minh 2 | Checks that the code satisfies S: the checks in `checks/` run green | coined |
| check | | none | phép kiểm | A test the machine can run, giving pass or fail | coined; name of the `checks/` folder |

## Problem space

| prefLabel | Code | schema.org | altLabel (vi) | definition | Source |
|---|---|---|---|---|---|
| problem space | | none | không gian bài toán | What the world needs, without mentioning the software | Dorst and Cross 2001; Millett, `isbn-9781118714706` section 27 |
| Ends | | none | điều muốn đạt | The world to reach, without the means of reaching it | OMG BMM 1.3 section 8.2 |
| Vision | | none | tầm nhìn | A long-term picture, possibly never fully reached | BMM 8.2 |
| Goal | G | none | mục tiêu | A state to reach, stated qualitatively | BMM 8.2 |
| Objective | O | none | chỉ tiêu | A measurable goal with a deadline | BMM 8.2.5 |
| Influencer | IF | none | yếu tố ảnh hưởng | Something real that can change whether the Ends are reached; neutral, not yet judged good or bad | BMM 7.3.5, 8.5 |
| Assessment | AS | none | đánh giá | A judgment about an Influencer's impact on the Ends | BMM 7.3.6 |
| Potential Impact | | none | tác động | Risk or Potential Reward of an Assessment | BMM |
| Business Policy | BP | none | quy định | A rule the owner sets; the agent may not choose otherwise | BMM (Directive) |
| domain knowledge | K | none | quy luật môi trường | What always holds about the environment, including the behavior of people and agents (indicative statements) | Zave and Jackson 1997, `isbn-9781000593815` section 45 |
| phenomenon | PH | none | hiện tượng | An action or state of the environment, sorted by who controls it and whether the software sees it | Zave and Jackson 1997 section 4 |
| environment-controlled, hidden | | none | môi trường điều khiển, phần mềm không thấy | A kind of phenomenon | Zave and Jackson 1997 section 4 |
| environment-controlled, shared | | none | môi trường điều khiển, phần mềm thấy | A kind of phenomenon | as above |
| machine-controlled | | none | phần mềm điều khiển | A kind of phenomenon | as above |
| requirement | R | none | yêu cầu | The environment the owner wants once the software exists (optative statements) | Zave and Jackson 1997 |
| designation | | ≈ `schema:description` | lời giải thích | A plain-language explanation that ties a term to something real | Zave and Jackson 1997 section 2 |
| motivating scenario | MS | none | chuyện thật | A real story the customer ran into, with the solution the customer hopes for | Grüninger and Fox 1995 |
| competency question | CQ | ≈ `schema:Question` | câu hỏi năng lực | A question the software must answer, drawn from a scenario, possibly in tiers | Grüninger and Fox 1995 |
| as-is process | | none | quy trình hôm nay | The steps, who does them and what data passes through, before the software exists | Harmon, *Business Process Change 4th*, `isbn-9780128158487` section 149 ("As-Is process diagram"), looked up 2026-12-12 |
| actor | | `schema:Person`, `schema:Organization` | ai làm | Roles and number of people in the process | Larman, *Applying UML and Patterns 3rd*, `oreilly-0131489062` section 120; Wiegers, `oreilly-0735622671` section 92, looked up 2026-12-12. In the books, actors also include organizations, software and machines; the framework uses the term more narrowly |
| use case | | none | việc dùng | A collection of related scenarios in which actors use a system to reach a goal; a column of the Subdomains table in the DDD method pack (C-89) | Larman, *Applying UML and Patterns*, `oreilly-0131489062` section 76 paragraph 1, looked up 2026-12-13; Khononov, *Learning Domain-Driven Design*, `isbn-9781098100124` section 21 paragraph 1 |
| entity | | none | thực thể | A business thing that the use cases of one subdomain act on, such as an order or a ticket; a column of the Subdomains table in the DDD method pack (C-89) | Khononov, *Learning Domain-Driven Design*, `isbn-9781098100124` section 21 paragraph 1 ("business entities"), looked up 2026-12-13 |
| scope | | none | phạm vi | In scope and out of scope | Grüninger and Fox; `oreilly-0642572308322` section 58 |
| glossary | | `schema:DefinedTermSet` | bảng thuật ngữ | The customer's set of terms | schema.org |
| term | | `schema:DefinedTerm` | thuật ngữ | One entry in a glossary | schema.org; SKOS Concept |
| prefLabel | | `schema:name` | nhãn chính | The main name, at most one per language | SKOS |
| altLabel | | `schema:alternateName` | tên khác | Another name, a synonym | SKOS |
| hiddenLabel | | none | tên ẩn | A name the machine uses (a configuration key, an identifier in code) that prose does not use; it points to the prefLabel (C-143) | SKOS (W3C Recommendation 2009, `skos:hiddenLabel`; not checked in the corpus) |
| definition | | `schema:description` | định nghĩa | In a glossary this is the designation | SKOS |
| subdomain | SD | none | miền con | A part of the problem domain, classed as core, supporting or generic | DDD |
| Unknowns | | none | chưa biết | Things without a value or answer yet, marked TBD (To Be Determined) or TBR (To Be Resolved), with who will answer | INCOSE, `isbn-9781394152742` section 104 paragraph 65, section 209 |

## Solution space

| prefLabel | Code | schema.org | altLabel (vi) | definition | Source |
|---|---|---|---|---|---|
| solution space | | none | không gian lời giải | What you choose to reach the problem space. Made of the Specification and the Design | Millett, as above |
| Specification | S | none | lời hứa ở cửa | What the software takes and gives; uses only phenomena the software sees | Zave and Jackson 1997 |
| system requirement | SR | none | yêu cầu hệ thống | One row of the Specification | Sommerville, via Laplante `isbn-9781000593815` section 23 |
| known limitation | KL | none | giới hạn đã biết | Something the solution does not promise, known in advance | coined |
| architecture quantum | | none | lượng tử kiến trúc | "An architecture quantum establishes the scope for a set of architectural characteristics": an independently deployable part. Settled by the owner at gate 2 when it trades cost or operations | *Fundamentals of Software Architecture 2nd*, `isbn-9781098175504` section 55 |
| Design | | none | thiết kế, bên trong máy | How it works inside the machine | Sommerville (design specification) |
| architecture characteristic | AC | none | đặc tính kiến trúc | Something the software must have besides business function, with a threshold | *Fundamentals of Software Architecture 2nd*, `isbn-9781098175504` section 37, 43 |
| fitness function | | none | phép đo đặc tính | A check that tells how close the design is to an architectural goal | `isbn-9781492097532` section 20; `isbn-9781098112226` section 26 |
| bounded context | BC | none | ngữ cảnh ràng buộc | A boundary within which a model and its shared language have one consistent meaning | DDD |
| partitioning | | none | cách chia | How the top-level folders of the code are divided: by technical capability (technical partitioning) or by workflow and domain (domain partitioning); declared per level in `acf.toml` (SR-47) | *Fundamentals of Software Architecture* 2e, `isbn-9781098175504` section 81 ("Domain-partitioned architectures separate top-level components by workflows and/or domains.") and section 82 ("Technically partitioned architectures separate top-level components based on technical capabilities rather than discrete workflows.") |. The value `domain` means domain partitioning; it is not `domain` in the sense of a sphere of knowledge (Evans, `oreilly-0321125215` section 285), which `subdomain` and `domain knowledge` use (C-143)
| ubiquitous language | | `schema:DefinedTermSet` | ngôn ngữ chung | The terms inside one bounded context | DDD |
| decision | D | none | quyết định | An architecture or technology decision, with the options recorded | ADR |
| context | | none | bối cảnh | The forces that make a decision necessary; a column of the decision table | *Fundamentals of Software Architecture* 2e, `isbn-9781098175504` section 205 ("The Context section of an ADR specifies the forces at play.") |
| consequences | | none | hệ quả | What each option gains and loses; a column of the decision table | as above, section 207 ("The Consequences section of an ADR forces an architect to describe the overall impact of an architectural decision") |
| compliance | | none | cách giữ | How a decision is kept: an SR, a check, or `manual:` with a reason; a column of the decision table and, for design constraints, of `choices.md` (C-130) | as above, section 208 ("The Compliance section states how the architectural decision will be measured and governed.") |
| decision status | | `schema:creativeWorkStatus` | trạng thái | `accepted`, or `superseded by D-m`; a column of the decision table | as above, section 204 ("Every ADR has one of three statuses: Proposed, Accepted, or Superseded.") |
| status | | none | trạng thái | The column that says where a row stands; each table lists its own values: Argument (`met`, or met with limits), Slices (`planned`, `open`, `closed`), PC (`open`, `closed`); decisions use `decision status` (C-143) | coined |
| parallel change | PC | none | thay song song | Replacing a component by building the new one beside the old, moving every caller over, then deleting the old; also one row of the Parallel changes table in the Design | *Continuous Deployment*, `isbn-9781098146719` section 37 ("Expand and contract (or parallel change)"); C-110 |
| replacee | | `schema:replacee` | cái bị thay | The old thing a parallel change replaces: a path in the repo; a column of the Parallel changes table | schema.org (`ReplaceAction`: "The act of editing a recipient by replacing an old object with a new object.") |
| replacer | | `schema:replacer` | cái thay | The new thing a parallel change moves callers to; a column of the Parallel changes table | schema.org (`replacer`: "The object that replaces.") |
| closes with | | none | đóng cùng lát | The slice by whose closing the replacee must be gone; a column of the Parallel changes table | coined (C-133) |
| no parallel change | | none | không cần thay song song | Words written in the Consequences of a superseding decision, with a reason, when the replacement needs no Parallel changes row | coined (C-134) |
| design constraint | CO | none | ràng buộc thiết kế | A place where the how must be stated; comes with a rationale | INCOSE `isbn-9781394152742` section 104; Wiegers `oreilly-0735622671` section 126 |
| rationale | | none | vì sao, lý do | A sentence saying why a requirement or constraint exists | as above |
| trace | | `schema:isBasedOn` | gốc | A solution-space row pointing to a problem-space row | schema.org (`isBasedOn`) |
| change proposal | | none | đề xuất thay đổi | A change put forward to the main branch for review before it is merged; a pull request on GitHub, a merge request on GitLab | coined (C-158); books use "pull request" as the general word, `isbn-9781633438125` section 37 |
| owner approval | | none | lượt chốt của chủ dự án | The owner's approval on exactly one version (commit) of a change proposal; a new version voids it | coined (C-158); close to approvals dismissed on new commits, `isbn-9781801813358` section 573 |
| direct push | | none | đẩy thẳng | A change that reaches the main branch without a change proposal | `isbn-9781836206057` section 164 |
| trust root | | none | gốc tin cậy | ACF's own sense: the files the checks rely on (`acf` config, CI steps, the code owner list); changing them needs an owner approval. Not the security term "root of trust" (the anchor of a security chain): here it is a set of files in the repo, not a component or key that anchors a cryptographic chain | own sense (C-158); "root of trust": `isbn-9781394254699` section 332 |
| code owner | | none | người giữ tệp | The person who must approve changes that touch a set of files | `isbn-9781633438781` section 191; `isbn-9781801813358` section 470 |
| code hosting | | none | lưu trữ mã | Where the main branch is kept, change proposals are received, approvals are recorded and checks run (SD-8) | `isbn-9781491911204` section 199; `isbn-9781484258507` section 39 |

## Choices (four quadrants)

| prefLabel | Code | schema.org | altLabel (vi) | definition | Source |
|---|---|---|---|---|---|
| choice | C | `schema:ChooseAction` | lựa chọn | One time the owner chooses between options | schema.org |
| option | | `schema:actionOption` | phương án | One option the agent puts forward | schema.org |
| recommendation | | `schema:Recommendation` | lời khuyên | The agent's suggestion of which option to pick; not a choice | schema.org |
| choice type | | none | loại | Goal, Business Policy, design constraint, or suggestion | Wiegers, as above |
| suggestion | | none | gợi ý | An idea from the owner that the agent may depart from with a reason | Wiegers, as above |
| public fact | ① | none | công khai, sự thật | Something with a checkable source; the agent looks it up and records it as a K | coined, from the owner's document on the four-quadrant model |
| public choice | ② | none | công khai, lựa chọn | Something the agent decides when it has a source; recorded in the Design or an ADR | coined, as above |
| private fact | ③ | none | riêng, sự thật | Something only the owner knows; given once | coined, as above; BMM calls the internal kinds internal Influencers |
| private choice | ④ | `schema:ChooseAction` | riêng, lựa chọn | Something only the owner decides; the agent puts forward options | coined, as above |
| reference corpus | | none | bộ não sách | The public texts (books) the agent looks up verbatim as sources for quadrants ① and ② | corpus: *Natural Language Annotation for Machine Learning*, `isbn-9781449332693` section 12 ("a collection of machine-readable texts"), looked up 2026-12-12; the compound name is coined (C-66) |
| project corpus | | none | bộ não dự án | The owner's assurance case in the repo (quadrants ③ and ④), looked up and quote-checked with `acf project` (C-65, C-137) | as above; the compound name is coined (C-66) |

## People and time

| prefLabel | Code | schema.org | altLabel (vi) | definition | Source |
|---|---|---|---|---|---|
| owner | | `schema:Person` | chủ dự án | The only person who may change Ends, R, BP, architecture characteristics and trade-offs | coined; ≠ product owner (Scrum): a product owner prioritizes the backlog and does not set goals (Robertson, *Mastering the Requirements Process 4th*, `isbn-9780137969647` section 70, looked up 2026-12-12) |
| agent | | `schema:agent` (property); PROV-O `SoftwareAgent` | agent | An AI program working on someone's behalf | schema.org; PROV-O |
| user | | none | người dùng | A person who downloads the framework to use on their own project | Wiegers, *More About Software Requirements*, `oreilly-0735622671` section 92 (a user is a stakeholder who uses the system, directly or indirectly), looked up 2026-12-12 |
| customer | | none | khách hàng | The person or organization that asks for the software or receives it; their words are the source of the requirements. May be the owner, or someone the owner works for | INCOSE, `isbn-9781394152742` section 29 ("requesting or procuring a work product and/or will be the recipient of the work product when delivered"), looked up 2026-12-14; C-120 |
| stakeholder | | none | bên liên quan | "An individual or group who is actively involved in the project, who is affected by the project, or who can influence its outcome"; includes the customer and the users | Wiegers, *More About Software Requirements*, `oreilly-0735622671` section 21, looked up 2026-12-14; C-120 |
| attributed to | | `schema:agent`; PROV-O `wasAttributedTo` | ai nói | Who said or set a row | PROV-O |
| date | | `schema:endTime`; PROV-O `generatedAtTime` | khi nào | The day a row was said, settled or checked | schema.org; PROV-O |
| verified by | | none | đã kiểm là đúng bởi | Who checked that a K is true, how and when | Zave and Jackson 1997 |
| confirmed by | | none | khách đã xác nhận | The owner confirming an R, and when | coined |
| stakeholder statement | ST | `schema:Quotation` | lời | What someone said, kept verbatim (or pseudonymized, C-124); one row of `problem-space/stakeholder-statements.md`. Columns: date, attributed to, type, text, parent item | schema.org (`Quotation`: "A quotation."; `text`: "The textual content of this CreativeWork."); C-103 |
| proposal | | none | đề xuất | A stakeholder statement that is not yet a decision (C-123); was called `statement` before C-129 | Wiegers, *Software Requirements* 3e, `isbn-9780735679658` section 300 (status Proposed) |
| approval | | `schema:AcceptAction` | lời chốt | The owner adopting a decision the agent read back, or answering a question that already gave options and consequences (C-123) | as above (status Approved); schema.org (`AcceptAction`: "The act of committing to/adopting an object.") |
| parent item | | `schema:parentItem` | trả lời cho | The C row, gate or PR a stakeholder statement answers | schema.org (`parentItem`: "The parent of a question, answer or item in general.") |

## Lifecycle

| Step | prefLabel | altLabel (vi) |
|---|---|---|
| 1 | Tell | Chủ dự án kể vấn đề |
| 2 | Problem space | Agent viết problem space |
| 3 | Confirm | Chủ dự án xác nhận R |
| 4 | Specification | Agent viết lời hứa ở cửa |
| 5 | Proof 1 | Máy kiểm S, K ⊢ R |
| 6 | Cold read | Một agent mới thử đoán |
| 7 | Red checks | Viết phép kiểm, chạy đỏ |
| 8 | Design and code | Thiết kế và code |
| 9 | Proof 2 | Phép kiểm chạy xanh |

All step names are coined, except "Specification". "Cold read" and "Red checks" are not looked up yet.

The steps run in two tiers with three gates (C-68): steps 1–3 once per product, steps 4–9 once per slice.

| Gate | prefLabel | altLabel (vi) | Source |
|---|---|---|---|
| 1 | Gate 1: the problem | Cổng 1: chốt bài toán | coined |
| 2 | Gate 2: the plan | Cổng 2: chốt kế hoạch | coined |
| 3 | Gate 3: end of slice | Cổng 3: kết thúc lát | coined |

"gated pipeline" (pipeline có cổng) is coined: the agent prepares, the owner settles everything waiting at a gate in one set of A/B questions.

## Draft terms

Core, Frame and Pluggable were settled on 2026-12-12 (C-51) and are used in the README section Positioning and core. The other rows are still draft terms.

| prefLabel | altLabel (vi) | definition | Source |
|---|---|---|---|
| Core | lõi | The assurance case of each vertical slice, plus the rule that only the owner may change a claim | coined |
| Frame | khung | What keeps the Core checkable: three columns, one-way trace, who edits what, lifecycle | coined |
| Pluggable | phần thay được | What can be swapped while it stays this framework: DDD/ADD, SDD, BMM, SKOS, markdown, check tools | coined |
| Plug-in point | ổ cắm | A place where a design method plugs into the framework | coined |
| method pack | gói phương pháp | A design method plugged into `acf`: steps with source addresses, extra template columns, and rules `acf check` can test; enabled by the `methods` key (C-71, C-89) | coined |
| business domain | nghiệp vụ | The customer-business row in the four-topics figure: all of a company's subdomains, the service it provides to its customers | DDD: "All of a company’s subdomains form its business domain: the service it provides to its customers." Khononov, *Learning Domain-Driven Design*, `isbn-9781098100124` section 9, looked up 2026-12-12. Renamed from "Business" by the owner (C-80) |
