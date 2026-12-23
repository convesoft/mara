; Tests of pgTAP: a statement `SELECT` of one assertion, and a test function. `plan`, `finish`, `skip`,
; `diag` and the like are no assertions, and neither is a `SELECT` inside another statement.
;
; The first pattern takes an assertion whose last argument is a plain string and its description, which
; is the test's name. A quote inside it stays doubled. The second takes every other assertion and names
; it by the whole call, which no case of `pg_prove` has. Their conditions exclude each other.
;
; Which argument is the description depends on the overload that PostgreSQL picks. The grammar nests a
; list for each argument, so `@_one` to `@_six` capture the functions called with so many, and the
; first pattern leaves out those without a description there, as `is(have, want)`. Some functions take
; one only in some calls with that many arguments:
; - `@_form3` to `@_form5`, with as many: when the argument before it is a plain string. After an array
;   or a cast, as in `function_returns('f', ARRAY['int'], 'text')`, it can be a value.
; - `@_domain` with three: when both others are plain strings.
; - `@_throws` with three: when the second is no error code, which has five bytes.
; - `@_index` with three: when it has no parenthesis, which pgTAP takes for an expression.
; A string that PostgreSQL can read as an array, `'{…}'` or `'[1:2]={…}'`, is never taken for one.
;
; Each branch needs a capture of its own, because tree-sitter drops a match whose captures another one
; holds too.
((toplevel_stmt (stmt (SelectStmt (select_no_parens [
  (simple_select (opt_target_list (target_list . (target_el . (a_expr . (a_expr . (c_expr (func_expr [
    (func_application (func_name) @_assertion @_one (func_arg_list . (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_two (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_three (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_four (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_five (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_six (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_form3 (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_before) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_form4 (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_before) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_form5 (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_before) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_domain (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) @_pair (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_throws (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_message) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_index (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name @_plain))
    (func_application (func_name) @_assertion @_more (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list)))))) (func_arg_expr) @test.name))
  ])) .) .)))))
  (select_clause (simple_select (opt_target_list (target_list . (target_el . (a_expr . (a_expr . (c_expr (func_expr [
    (func_application (func_name) @_assertion @_one (func_arg_list . (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_two (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_three (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_four (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_five (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_six (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_form3 (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_before) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_form4 (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_before) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_form5 (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_before) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_domain (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) @_pair (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_throws (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_message) (func_arg_expr) @test.name))
    (func_application (func_name) @_assertion @_index (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @test.name @_plain))
    (func_application (func_name) @_assertion @_more (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list)))))) (func_arg_expr) @test.name))
  ])) .) .))))))
])) @test.definition))
  (#match? @_assertion "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(ok|pass|fail|is|isnt|matches|imatches|doesnt_i?match|(un)?i?alike|unialike|cmp_ok|isa_ok|can|fk_ok|row_eq|lives_ok|throws_(ok|i?like|i?matching)|performs_(ok|within)|results_(eq|ne)|(set|bag)_(eq|ne|has|hasnt)|has(nt)?_(cast|column|composite|domain|enum|extension|fk|foreign_table|function|group|index|inherited_tables|language|leftop|materialized_view|opclass|operator|pk|relation|rightop|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)|has_(check|unique)|col_(has_check|has(nt)?_default|default_is|type_is|not_null|is_null|is(nt)?_(fk|pk)|is_unique)|is(nt)?_(aggregate|ancestor_of|definer|descendent_of|empty|member_of|normal_function|partitioned|procedure|strict|superuser|window)|is_(clustered|indexed|partition_of)|index_is_(partial|primary|type|unique)|(domain_type_is|domain_type_isnt|enum_has_labels|cast_context_is|function_lang_is|function_returns|language_is_trusted|policy_cmd_is|policy_roles_are|rule_is_instead|rule_is_on|trigger_is|volatility_is)|(composite|db|foreign_table|function|index|language|materialized_view|opclass|relation|schema|sequence|table|tablespace|type|view)_owner_is|(any_column|column|database|fdw|function|language|schema|sequence|server|table|tablespace)_privs_are|(cast|column|domain|enum|extension|foreign_table|function|group|language|materialized_view|opclasse|operator|partition|policie|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)s_are|indexes_are)$")
  (#match? @test.name "^'[^\\S\\n\\r]*([^'\\s{\\[]|''|\\[[^'\\n\\r0-9+-])([^'\\n\\r]|'')*'$")
  (#set! test.name.quoted)
  (#match? @_one "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(pass|fail)$")
  (#not-match? @_two "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?((un)?i?alike|unialike|doesnt_i?match|i?matches|is|isnt|isa_ok|row_eq|performs_ok|volatility_is|enum_has_labels|rule_is_instead|throws_\\w+|col_\\w+|index_is_\\w+|\\w+_owner_is|domain_type_\\w+|(results|set|bag)_\\w+|function_(lang_is|returns)|has(nt)?_(cast|column|index|leftop|rightop|rule|trigger)|is(nt)?_(ancestor_of|descendent_of|member_of)|is_(clustered|indexed|partition_of)|(columns|indexes|partitions|policies|rules|triggers)_are)$")
  (#not-match? @_three "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(isa_ok|cmp_ok|performs_within|cast_context_is|trigger_is|rule_is_on|is_(clustered|indexed)|index_is_\\w+|(function|index)_owner_is|col_(default|type)_is|has(nt)?_operator|policy_(cmd_is|roles_are)|\\w+_privs_are|function_lang_is|function_returns|volatility_is|domain_type_is(nt)?|throws_ok|has_index)$")
  (#not-match? @_four "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(fk_ok|index_is_type|is_partition_of|function_owner_is|is(nt)?_(ancestor|descendent)_of|(column|function)_privs_are|function_lang_is|function_returns|volatility_is|col_type_is|domain_type_is(nt)?|policy_cmd_is|rule_is_on)$")
  (#not-match? @_five "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(trigger_is|col_type_is)$")
  (#not-match? @_six "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(fk_ok)$")
  (#match? @_form3 "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(function_lang_is|function_returns|volatility_is)$")
  (#match? @_form4 "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(function_lang_is|function_returns|volatility_is|col_type_is|domain_type_is(nt)?|policy_cmd_is|rule_is_on)$")
  (#match? @_form5 "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(col_type_is)$")
  (#match? @_domain "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(domain_type_is(nt)?)$")
  (#match? @_throws "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(throws_ok)$")
  (#match? @_index "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(has_index)$")
  (#match? @_before "^'([^']|'')*'$")
  (#match? @_pair "^'([^']|'')*'\\s*,\\s*'([^']|'')*'$")
  (#match? @_message "^'(([ -&(-~]|''){0,4}|([^']|''){6,})'$")
  (#not-match? @_plain "[(]"))

((toplevel_stmt (stmt (SelectStmt (select_no_parens [
  (simple_select (opt_target_list (target_list . (target_el . (a_expr . (a_expr . (c_expr (func_expr [
    (func_application (func_name) @_assertion (func_arg_list (func_arg_expr) @_last)) @test.name @test.derived
    (func_application (func_name) @_assertion @_one (func_arg_list . (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_two (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_three (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_four (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_five (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_six (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_form3 (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_other_before) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_form4 (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_other_before) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_form5 (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_other_before) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_domain (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) @_other_pair (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_throws (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_other_message) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_index (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value @_expression)) @test.name @test.derived
    (func_application (func_name) @_assertion @_bare "(" . (comment)* . ")") @test.name @test.derived
  ])) .) .)))))
  (select_clause (simple_select (opt_target_list (target_list . (target_el . (a_expr . (a_expr . (c_expr (func_expr [
    (func_application (func_name) @_assertion (func_arg_list (func_arg_expr) @_last)) @test.name @test.derived
    (func_application (func_name) @_assertion @_one (func_arg_list . (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_two (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_three (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_four (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_five (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_six (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_form3 (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_other_before) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_form4 (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_other_before) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_form5 (func_arg_list (func_arg_list (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_other_before) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_domain (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) @_other_pair (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_throws (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr) @_other_message) (func_arg_expr) @_value)) @test.name @test.derived
    (func_application (func_name) @_assertion @_index (func_arg_list (func_arg_list (func_arg_list . (func_arg_expr)) (func_arg_expr)) (func_arg_expr) @_value @_expression)) @test.name @test.derived
    (func_application (func_name) @_assertion @_bare "(" . (comment)* . ")") @test.name @test.derived
  ])) .) .))))))
])) @test.definition))
  (#match? @_assertion "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(ok|pass|fail|is|isnt|matches|imatches|doesnt_i?match|(un)?i?alike|unialike|cmp_ok|isa_ok|can|fk_ok|row_eq|lives_ok|throws_(ok|i?like|i?matching)|performs_(ok|within)|results_(eq|ne)|(set|bag)_(eq|ne|has|hasnt)|has(nt)?_(cast|column|composite|domain|enum|extension|fk|foreign_table|function|group|index|inherited_tables|language|leftop|materialized_view|opclass|operator|pk|relation|rightop|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)|has_(check|unique)|col_(has_check|has(nt)?_default|default_is|type_is|not_null|is_null|is(nt)?_(fk|pk)|is_unique)|is(nt)?_(aggregate|ancestor_of|definer|descendent_of|empty|member_of|normal_function|partitioned|procedure|strict|superuser|window)|is_(clustered|indexed|partition_of)|index_is_(partial|primary|type|unique)|(domain_type_is|domain_type_isnt|enum_has_labels|cast_context_is|function_lang_is|function_returns|language_is_trusted|policy_cmd_is|policy_roles_are|rule_is_instead|rule_is_on|trigger_is|volatility_is)|(composite|db|foreign_table|function|index|language|materialized_view|opclass|relation|schema|sequence|table|tablespace|type|view)_owner_is|(any_column|column|database|fdw|function|language|schema|sequence|server|table|tablespace)_privs_are|(cast|column|domain|enum|extension|foreign_table|function|group|language|materialized_view|opclasse|operator|partition|policie|role|rule|schema|sequence|table|tablespace|trigger|type|user|view)s_are|indexes_are)$")
  (#not-match? @_last "^'[^\\S\\n\\r]*([^'\\s{\\[]|''|\\[[^'\\n\\r0-9+-])([^'\\n\\r]|'')*'$")
  (#match? @_value "^'[^\\S\\n\\r]*([^'\\s{\\[]|''|\\[[^'\\n\\r0-9+-])([^'\\n\\r]|'')*'$")
  (#not-match? @_one "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(pass|fail)$")
  (#match? @_two "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?((un)?i?alike|unialike|doesnt_i?match|i?matches|is|isnt|isa_ok|row_eq|performs_ok|volatility_is|enum_has_labels|rule_is_instead|throws_\\w+|col_\\w+|index_is_\\w+|\\w+_owner_is|domain_type_\\w+|(results|set|bag)_\\w+|function_(lang_is|returns)|has(nt)?_(cast|column|index|leftop|rightop|rule|trigger)|is(nt)?_(ancestor_of|descendent_of|member_of)|is_(clustered|indexed|partition_of)|(columns|indexes|partitions|policies|rules|triggers)_are)$")
  (#match? @_three "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(isa_ok|cmp_ok|performs_within|cast_context_is|trigger_is|rule_is_on|is_(clustered|indexed)|index_is_\\w+|(function|index)_owner_is|col_(default|type)_is|has(nt)?_operator|policy_(cmd_is|roles_are)|\\w+_privs_are)$")
  (#match? @_four "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(fk_ok|index_is_type|is_partition_of|function_owner_is|is(nt)?_(ancestor|descendent)_of|(column|function)_privs_are)$")
  (#match? @_five "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(trigger_is)$")
  (#match? @_six "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(fk_ok)$")
  (#match? @_form3 "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(function_lang_is|function_returns|volatility_is)$")
  (#match? @_form4 "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(function_lang_is|function_returns|volatility_is|col_type_is|domain_type_is(nt)?|policy_cmd_is|rule_is_on)$")
  (#match? @_form5 "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(col_type_is)$")
  (#match? @_domain "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(domain_type_is(nt)?)$")
  (#match? @_throws "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(throws_ok)$")
  (#match? @_index "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(has_index)$")
  (#not-match? @_other_before "^'([^']|'')*'$")
  (#not-match? @_other_pair "^'([^']|'')*'\\s*,\\s*'([^']|'')*'$")
  (#not-match? @_other_message "^'(([ -&(-~]|''){0,4}|([^']|''){6,})'$")
  (#match? @_expression "[(]")
  (#match? @_bare "(?i)^((\\w+|\"[^\"]+\")\\s*\\.\\s*)?(pass|fail)$"))

; `runtests()` takes the functions whose name starts with `test` and calls them without arguments.
((CreateFunctionStmt
  (kw_function)
  (func_name) @test.name
  (func_args_with_defaults . "(" . (comment)* . ")")) @test.definition
  (#match? @test.name "^(.*\\.)?\\s*\"?test[^.]*$"))
