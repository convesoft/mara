# Product

Use [ordinary Markdown](format.mara.md) for a project's explanations and examples. Give a statement its own item when you need to [link to it](identity.mara.md#relations-and-mentions) or [check it against code](project.mara.md#ground-a-change-in-a-lean-project).

## Goals

---

<a id="01M7BF6H538WCKRHK34YZGH46D"></a>

### One source for knowledge and documentation

| Type | Goal |
| --- | --- |
| ID | GOAL-ONE-SOURCE |
| Status | Accepted |

Project knowledge lives in Git-tracked Markdown files that are both the editable source and the published documentation. No database, index, export or tool response is authoritative.

---

<a id="01M7BF6H5B5Q7V0GB9CFXF1KJ8"></a>

### Agents work from the relevant knowledge, not the whole corpus

| Type | Goal |
| --- | --- |
| ID | GOAL-BOUNDED-CONTEXT |
| Status | Accepted |

An agent finds, reads and follows the items relevant to its task in bounded steps, without loading the corpus.

---

<a id="01M7BF6H5JHS6GZ8CMB98MBTMM"></a>

### Operations stay fast as projects grow

| Type | Goal |
| --- | --- |
| ID | GOAL-FAST-AT-SCALE |
| Status | Accepted |

The cost of an operation follows what changed and what the operation reads, not the size of the repository.
