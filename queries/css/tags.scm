; Declarations of CSS: every rule, named by its selector list, and every at-rule, named by its
; keyword. The grammar has no such query of its own.

(rule_set (selectors) @name) @definition.rule

(charset_statement "@charset" @name) @definition.at_rule
(import_statement "@import" @name) @definition.at_rule
(keyframes_statement ["@keyframes" (at_keyword)] @name) @definition.at_rule
(media_statement "@media" @name) @definition.at_rule
(namespace_statement "@namespace" @name) @definition.at_rule
(scope_statement "@scope" @name) @definition.at_rule
(supports_statement "@supports" @name) @definition.at_rule
(at_rule (at_keyword) @name) @definition.at_rule
; A statement in a block whose condition the grammar does not read, as `@layer theme.dark;`.
(postcss_statement (at_keyword) @name) @definition.at_rule
