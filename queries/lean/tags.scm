; Mara's tags query for tree-sitter-lean-lazy, which has none of its own: the namespaces,
; definitions, theorems and types of Lean 4. A declaration with `open … in` or another such command
; before it starts at that command, so that a marker above both belongs to it. An instance without a
; name and an example go by their keyword.

(namespace (identifier) @name) @definition.module

(module
  [
    (declaration name: (identifier) @name)
    (declaration kind: ["instance" "example"] @name !name)
    (structure name: (identifier) @name)
    (inductive name: (identifier) @name)
  ] @definition.function)

(module
  (in_command
    [
      (declaration name: (identifier) @name)
      (declaration kind: ["instance" "example"] @name !name)
      (structure name: (identifier) @name)
      (inductive name: (identifier) @name)
    ]) @definition.function)

(module
  (in_command
    (in_command
      [
        (declaration name: (identifier) @name)
        (declaration kind: ["instance" "example"] @name !name)
        (structure name: (identifier) @name)
        (inductive name: (identifier) @name)
      ])) @definition.function)

; After three or more such commands, only the declaration itself.
(in_command
  (in_command
    (in_command
      [
        (declaration name: (identifier) @name)
        (declaration kind: ["instance" "example"] @name !name)
        (structure name: (identifier) @name)
        (inductive name: (identifier) @name)
      ] @definition.function)))
