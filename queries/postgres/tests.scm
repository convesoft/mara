; Tests of pgTAP: a `SELECT` of one assertion, and a test function. `plan`, `finish`, `skip`, `diag` and
; the like are no assertions.
;
; An assertion's last argument is its description, which is the test's name when it is a plain string.
; A quote inside it stays doubled.

((simple_select
  (kw_select)
  .
  (opt_target_list . (target_list . (target_el . (a_expr (a_expr (c_expr (func_expr
    (func_application
      (func_name) @_assertion
      (func_arg_list (func_arg_expr) @test.name . (comment)* .)))))) .) .))) @test.definition
  (#match? @test.name "^'([^'\\n]|'')+'$")
  (#set! test.name.quoted)
  (#match? @_assertion "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(ok|pass|fail|is|isnt|matches|imatches|doesnt_i?match|(un)?i?alike|unialike|cmp_ok|isa_ok|can|fk_ok|row_eq|lives_ok|throws_(ok|i?like|i?matching)|performs_(ok|within)|results_(eq|ne)|(set|bag)_(eq|ne|has|hasnt)|has(nt)?_(cast|column|composite|domain|enum|extension|fk|foreign_table|function|group|index|inherited_tables|language|leftop|materialized_view|opclass|operator|pk|relation|rightop|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)|has_(check|unique)|col_(has_check|has(nt)?_default|default_is|type_is|not_null|is_null|is(nt)?_(fk|pk)|is_unique)|is(nt)?_(aggregate|ancestor_of|definer|descendent_of|empty|member_of|normal_function|partitioned|procedure|strict|superuser|window)|is_(clustered|indexed|partition_of)|index_is_(partial|primary|type|unique)|(domain_type_is|domain_type_isnt|enum_has_labels|cast_context_is|function_lang_is|function_returns|language_is_trusted|policy_cmd_is|policy_roles_are|rule_is_instead|rule_is_on|trigger_is|volatility_is)|(composite|db|foreign_table|function|index|language|materialized_view|opclass|relation|schema|sequence|table|tablespace|type|view)_owner_is|(any_column|column|database|fdw|function|language|schema|sequence|server|table|tablespace)_privs_are|(cast|column|domain|enum|extension|foreign_table|function|group|language|materialized_view|opclasse|operator|partition|policie|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)s_are|indexes_are)$"))

; Another description, which `pg_prove` reports in another form, so the call is the name.
((simple_select
  (kw_select)
  .
  (opt_target_list . (target_list . (target_el . (a_expr (a_expr (c_expr (func_expr
    (func_application
      (func_name) @_assertion
      (func_arg_list (func_arg_expr) @_last . (comment)* .)) @test.name @test.derived)))) .) .))) @test.definition
  (#not-match? @_last "^'([^'\\n]|'')+'$")
  (#match? @_assertion "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(ok|pass|fail|is|isnt|matches|imatches|doesnt_i?match|(un)?i?alike|unialike|cmp_ok|isa_ok|can|fk_ok|row_eq|lives_ok|throws_(ok|i?like|i?matching)|performs_(ok|within)|results_(eq|ne)|(set|bag)_(eq|ne|has|hasnt)|has(nt)?_(cast|column|composite|domain|enum|extension|fk|foreign_table|function|group|index|inherited_tables|language|leftop|materialized_view|opclass|operator|pk|relation|rightop|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)|has_(check|unique)|col_(has_check|has(nt)?_default|default_is|type_is|not_null|is_null|is(nt)?_(fk|pk)|is_unique)|is(nt)?_(aggregate|ancestor_of|definer|descendent_of|empty|member_of|normal_function|partitioned|procedure|strict|superuser|window)|is_(clustered|indexed|partition_of)|index_is_(partial|primary|type|unique)|(domain_type_is|domain_type_isnt|enum_has_labels|cast_context_is|function_lang_is|function_returns|language_is_trusted|policy_cmd_is|policy_roles_are|rule_is_instead|rule_is_on|trigger_is|volatility_is)|(composite|db|foreign_table|function|index|language|materialized_view|opclass|relation|schema|sequence|table|tablespace|type|view)_owner_is|(any_column|column|database|fdw|function|language|schema|sequence|server|table|tablespace)_privs_are|(cast|column|domain|enum|extension|foreign_table|function|group|language|materialized_view|opclasse|operator|partition|policie|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)s_are|indexes_are)$"))

; `pass()` and `fail()`, which need none.
((simple_select
  (kw_select)
  .
  (opt_target_list . (target_list . (target_el . (a_expr (a_expr (c_expr (func_expr
    (func_application (func_name) @_assertion . "(" . ")") @test.name @test.derived)))) .) .))) @test.definition
  (#match? @_assertion "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(pass|fail)$"))

; `runtests()` takes the functions whose name starts with `test` and calls them without arguments.
((CreateFunctionStmt
  (kw_function)
  (func_name) @test.name
  (func_args_with_defaults . "(" . ")")) @test.definition
  (#match? @test.name "^(.*\\.)?\\s*\"?test[^.]*$"))
