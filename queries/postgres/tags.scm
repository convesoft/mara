; The declarations of a PostgreSQL file, which own its comment markers. The grammar has no `tags.scm`.
; A name keeps its schema and its quotes, as `billing.invoice`. The anchor before a name leaves out
; the other names of the statement, such as the parent of a partition.

; Tables, and changes of a table, whose name is that of the table.

(CreateStmt [(kw_table) (kw_exists)] . (comment)* . (qualified_name) @name) @definition.table
(CreateAsStmt (create_as_target (qualified_name) @name)) @definition.table
(CreateForeignTableStmt [(kw_table) (kw_exists)] . (comment)* . (qualified_name) @name) @definition.table
(AlterTableStmt (kw_table) (relation_expr [
  (qualified_name) @name
  (extended_relation_expr (qualified_name) @name)
])) @definition.table

; Other relations.

(ViewStmt (qualified_name) @name) @definition.view
(CreateMatViewStmt (create_mv_target (qualified_name) @name)) @definition.view
(CreateSeqStmt (qualified_name) @name) @definition.sequence
(IndexStmt [(opt_single_name) (name)] @name) @definition.index

; Functions, procedures and aggregates. Overloads have the same name and other lines.

(CreateFunctionStmt (func_name) @name) @definition.function
(DefineStmt (kw_aggregate) . (func_name) @name) @definition.function

; Types.

(DefineStmt (kw_type) . (any_name) @name) @definition.type
(CreateDomainStmt (any_name) @name) @definition.type

; What a table or the database does on its own.

(CreateTrigStmt (kw_trigger) . (name) @name) @definition.trigger
(CreateEventTrigStmt (kw_trigger) . (name) @name) @definition.trigger
(CreatePolicyStmt (name) @name) @definition.policy
(RuleStmt (kw_rule) . (name) @name) @definition.rule

; What holds or loads the others.

(CreateSchemaStmt [(ColId) (opt_single_name)] @name) @definition.module
(CreateExtensionStmt (name) @name) @definition.module
