; Tests of pgTAP: a statement `SELECT` of one assertion, and a test function. `plan`, `finish`, `skip`,
; `diag` and the like are no assertions, and neither is a `SELECT` inside another statement.
;
; An assertion's description is its test's name when it is a plain string. A quote inside it stays
; doubled. Which argument is the description depends on their number. The grammar nests a list for each
; argument, so `@_one` to `@_six` capture the functions called with so many. The pattern lists those
; that take no description there, as `is(have, want)`. `throws_ok` with three arguments takes one
; unless the second is an error code, which has five characters.
((toplevel_stmt (stmt (SelectStmt (select_no_parens [
  (simple_select (kw_select) . (opt_target_list . (target_list . (target_el . (a_expr (a_expr (c_expr (func_expr [
    (func_application (func_name) @_assertion @_one (func_arg_list . (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_two (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_three (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_four (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_five (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_six (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list)))))) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_throws (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_message) (func_arg_expr) @test.name))
  ])))) .) .)))
  (select_clause (simple_select (kw_select) . (opt_target_list . (target_list . (target_el . (a_expr (a_expr (c_expr (func_expr [
    (func_application (func_name) @_assertion @_one (func_arg_list . (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_two (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_three (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_four (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_five (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_six (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list)))))) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_throws (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_message) (func_arg_expr) @test.name))
  ])))) .) .))))
])) @test.definition))
  (#match? @_assertion "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(ok|pass|fail|is|isnt|matches|imatches|doesnt_i?match|(un)?i?alike|unialike|cmp_ok|isa_ok|can|fk_ok|row_eq|lives_ok|throws_(ok|i?like|i?matching)|performs_(ok|within)|results_(eq|ne)|(set|bag)_(eq|ne|has|hasnt)|has(nt)?_(cast|column|composite|domain|enum|extension|fk|foreign_table|function|group|index|inherited_tables|language|leftop|materialized_view|opclass|operator|pk|relation|rightop|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)|has_(check|unique)|col_(has_check|has(nt)?_default|default_is|type_is|not_null|is_null|is(nt)?_(fk|pk)|is_unique)|is(nt)?_(aggregate|ancestor_of|definer|descendent_of|empty|member_of|normal_function|partitioned|procedure|strict|superuser|window)|is_(clustered|indexed|partition_of)|index_is_(partial|primary|type|unique)|(domain_type_is|domain_type_isnt|enum_has_labels|cast_context_is|function_lang_is|function_returns|language_is_trusted|policy_cmd_is|policy_roles_are|rule_is_instead|rule_is_on|trigger_is|volatility_is)|(composite|db|foreign_table|function|index|language|materialized_view|opclass|relation|schema|sequence|table|tablespace|type|view)_owner_is|(any_column|column|database|fdw|function|language|schema|sequence|server|table|tablespace)_privs_are|(cast|column|domain|enum|extension|foreign_table|function|group|language|materialized_view|opclasse|operator|partition|policie|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)s_are|indexes_are)$")
  (#match? @test.name "^'([^'\\n]|'')+'$")
  (#set! test.name.quoted)
  (#match? @_one "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(pass|fail)$")
  (#not-match? @_two "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?((un)?i?alike|unialike|doesnt_i?match|i?matches|is|isnt|isa_ok|row_eq|performs_ok|volatility_is|enum_has_labels|rule_is_instead|throws_\\w+|col_\\w+|index_is_\\w+|\\w+_owner_is|domain_type_\\w+|(results|set|bag)_\\w+|function_(lang_is|returns)|has(nt)?_(cast|column|index|leftop|rightop|rule|trigger)|is(nt)?_(ancestor_of|descendent_of|member_of)|is_(clustered|indexed|partition_of)|(columns|indexes|partitions|policies|rules|triggers)_are)$")
  (#not-match? @_three "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(throws_ok|isa_ok|cmp_ok|performs_within|cast_context_is|trigger_is|rule_is_on|is_clustered|index_is_\\w+|(function|index)_owner_is|col_(default|type)_is|has(nt)?_operator|policy_(cmd_is|roles_are)|\\w+_privs_are)$")
  (#not-match? @_four "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(fk_ok|index_is_type|is_partition_of|(column|function)_privs_are)$")
  (#not-match? @_five "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(trigger_is)$")
  (#not-match? @_six "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(fk_ok)$")
  (#match? @_throws "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(throws_ok)$")
  (#match? @_message "^'(([^']|''){0,4}|([^']|''){6,})'$"))

; An assertion with another description or none, which `pg_prove` reports in another form, so the call
; is the name.
((toplevel_stmt (stmt (SelectStmt (select_no_parens [
  (simple_select (kw_select) . (opt_target_list . (target_list . (target_el . (a_expr (a_expr (c_expr (func_expr [
    (func_application (func_name) @_assertion (func_arg_list (func_arg_expr) @_last)) @test.name @test.derived
    (func_application (func_name) @_assertion @_one (func_arg_list . (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_two (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_three (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_four (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_five (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_six (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_throws (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_code) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_bare . "(" . ")") @test.name @test.derived
  ])))) .) .)))
  (select_clause (simple_select (kw_select) . (opt_target_list . (target_list . (target_el . (a_expr (a_expr (c_expr (func_expr [
    (func_application (func_name) @_assertion (func_arg_list (func_arg_expr) @_last)) @test.name @test.derived
    (func_application (func_name) @_assertion @_one (func_arg_list . (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_two (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_three (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_four (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_five (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_six (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_throws (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_code) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_bare . "(" . ")") @test.name @test.derived
  ])))) .) .))))
])) @test.definition))
  (#match? @_assertion "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(ok|pass|fail|is|isnt|matches|imatches|doesnt_i?match|(un)?i?alike|unialike|cmp_ok|isa_ok|can|fk_ok|row_eq|lives_ok|throws_(ok|i?like|i?matching)|performs_(ok|within)|results_(eq|ne)|(set|bag)_(eq|ne|has|hasnt)|has(nt)?_(cast|column|composite|domain|enum|extension|fk|foreign_table|function|group|index|inherited_tables|language|leftop|materialized_view|opclass|operator|pk|relation|rightop|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)|has_(check|unique)|col_(has_check|has(nt)?_default|default_is|type_is|not_null|is_null|is(nt)?_(fk|pk)|is_unique)|is(nt)?_(aggregate|ancestor_of|definer|descendent_of|empty|member_of|normal_function|partitioned|procedure|strict|superuser|window)|is_(clustered|indexed|partition_of)|index_is_(partial|primary|type|unique)|(domain_type_is|domain_type_isnt|enum_has_labels|cast_context_is|function_lang_is|function_returns|language_is_trusted|policy_cmd_is|policy_roles_are|rule_is_instead|rule_is_on|trigger_is|volatility_is)|(composite|db|foreign_table|function|index|language|materialized_view|opclass|relation|schema|sequence|table|tablespace|type|view)_owner_is|(any_column|column|database|fdw|function|language|schema|sequence|server|table|tablespace)_privs_are|(cast|column|domain|enum|extension|foreign_table|function|group|language|materialized_view|opclasse|operator|partition|policie|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)s_are|indexes_are)$")
  (#not-match? @_last "^'([^'\\n]|'')+'$")
  (#match? @_value "^'([^'\\n]|'')+'$")
  (#not-match? @_one "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(pass|fail)$")
  (#match? @_two "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?((un)?i?alike|unialike|doesnt_i?match|i?matches|is|isnt|isa_ok|row_eq|performs_ok|volatility_is|enum_has_labels|rule_is_instead|throws_\\w+|col_\\w+|index_is_\\w+|\\w+_owner_is|domain_type_\\w+|(results|set|bag)_\\w+|function_(lang_is|returns)|has(nt)?_(cast|column|index|leftop|rightop|rule|trigger)|is(nt)?_(ancestor_of|descendent_of|member_of)|is_(clustered|indexed|partition_of)|(columns|indexes|partitions|policies|rules|triggers)_are)$")
  (#match? @_three "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(isa_ok|cmp_ok|performs_within|cast_context_is|trigger_is|rule_is_on|is_clustered|index_is_\\w+|(function|index)_owner_is|col_(default|type)_is|has(nt)?_operator|policy_(cmd_is|roles_are)|\\w+_privs_are)$")
  (#match? @_four "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(fk_ok|index_is_type|is_partition_of|(column|function)_privs_are)$")
  (#match? @_five "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(trigger_is)$")
  (#match? @_six "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(fk_ok)$")
  (#match? @_throws "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(throws_ok)$")
  (#not-match? @_code "^'(([^']|''){0,4}|([^']|''){6,})'$")
  (#match? @_bare "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(pass|fail)$"))

; `runtests()` takes the functions whose name starts with `test` and calls them without arguments.
((CreateFunctionStmt
  (kw_function)
  (func_name) @test.name
  (func_args_with_defaults . "(" . ")")) @test.definition
  (#match? @test.name "^(.*\\.)?\\s*\"?test[^.]*$"))
