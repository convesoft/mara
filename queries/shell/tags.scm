; Functions of Bash and POSIX sh, for the tree-sitter-bash grammar, whose release has no tags query:
; `name() { …; }`, `function name { …; }` and `function name() { …; }`, with any compound command as
; the body.
(function_definition
  name: (word) @name) @definition.function
