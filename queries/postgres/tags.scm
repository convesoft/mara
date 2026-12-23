; The declarations of a PostgreSQL file, which own its comment markers. The grammar has no `tags.scm`.
; A name keeps its schema and its quotes, as `billing.invoice`. Where a statement has a second name of
; the same kind, such as the parent of a partition, the anchors take the first. They step over
; comments, because an anchor alone does not.

; Tables, and changes of a table, whose name is that of the table.

(CreateStmt [(kw_table) (kw_exists)] . (comment)* . (qualified_name) @name) @definition.table
(CreateAsStmt (create_as_target (qualified_name) @name)) @definition.table
(ExecuteStmt (create_as_target (qualified_name) @name)) @definition.table
(CreateForeignTableStmt [(kw_table) (kw_exists)] . (comment)* . (qualified_name) @name) @definition.table
(AlterTableStmt (kw_table) (relation_expr [
  (qualified_name) @name
  (extended_relation_expr (qualified_name) @name)
])) @definition.table

; Other relations, and what belongs to a table.

(ViewStmt (qualified_name) @name) @definition.view
(CreateMatViewStmt (create_mv_target (qualified_name) @name)) @definition.view
(CreateSeqStmt (qualified_name) @name) @definition.sequence
(IndexStmt [(opt_single_name) (name)] @name) @definition.index
(CreateStatsStmt [(opt_qualified_name) (any_name)] @name) @definition.statistics
(CreateTrigStmt (name) @name) @definition.trigger
(CreatePolicyStmt (name) @name) @definition.policy
(RuleStmt (name) @name) @definition.rule
(CreateAssertionStmt (any_name) @name) @definition.assertion

; Functions, procedures and aggregates. Overloads have the same name and other lines.

(CreateFunctionStmt (func_name) @name) @definition.function
(DefineStmt (func_name) @name) @definition.function

; Operators, types, collations and text search objects.

(DefineStmt (any_operator) @name) @definition.operator
(CreateOpClassStmt (any_name) @name) @definition.operator
(CreateOpFamilyStmt (any_name) @name) @definition.operator
(DefineStmt
  [
    (kw_type) (kw_collation) (kw_exists)
    (kw_parser) (kw_dictionary) (kw_template) (kw_configuration)
  ] . (comment)* . (any_name) @name) @definition.type
(CreateDomainStmt (any_name) @name) @definition.type
(CreateConversionStmt (kw_conversion) . (comment)* . (any_name) @name) @definition.conversion

; What a schema, a database or the cluster holds.

(CreateSchemaStmt [(ColId) (opt_single_name)] @name) @definition.module
; Without a name of its own, a schema has the name of its role.
(CreateSchemaStmt
  [(kw_schema) (kw_exists)] . (comment)* .
  (kw_authorization) (RoleSpec (NonReservedWord) @name)) @definition.module
(CreateExtensionStmt (name) @name) @definition.module
(CreatePLangStmt (name) @name) @definition.module
(CreateAmStmt (name) @name) @definition.module
(CreateEventTrigStmt (name) @name) @definition.trigger
(CreateFdwStmt (name) @name) @definition.server
(CreateForeignServerStmt [(kw_server) (kw_exists)] . (comment)* . (name) @name) @definition.server
(CreatePublicationStmt (name) @name) @definition.publication
(CreateSubscriptionStmt (kw_subscription) . (comment)* . (name) @name) @definition.subscription
(CreatedbStmt (name) @name) @definition.database
(CreateTableSpaceStmt (name) @name) @definition.tablespace
(CreateRoleStmt (RoleId) @name) @definition.role
(CreateUserStmt (RoleId) @name) @definition.role
(CreateGroupStmt (RoleId) @name) @definition.role
