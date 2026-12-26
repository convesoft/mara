; Mara's tags query for the tree-sitter grammar in Blood's repository, which has none of its own: the
; namespace, functions, types, constants, services, layers, bundles, traits and implementations.
; Attributes belong to their declaration. A dotted name, as in `fn User.check`, is one node for each
; part, and Mara takes the text from the first `@name` to the last. The token after a name keeps a
; match from ending within it. Comments can stand between any two tokens, so no pattern has a `.`
; anchor, and the text between two parts is any run of comments and dots. Anchors with comments between
; them, or a comment list on each side of the dot, make the query several times slower.

(namespace_item
  [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ [(identifier) (raw_identifier)] @name)*) @definition.module

(fn_item
  name: [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ name: [(identifier) (raw_identifier)] @name)*
  [(type_parameters) (parameters)]) @definition.function

(trait_item
  name: [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ name: [(identifier) (raw_identifier)] @name)*
  [(type_parameters) "{"]) @definition.interface

(struct_item
  name: [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ name: [(identifier) (raw_identifier)] @name)*
  [(type_parameters) "{"]) @definition.class

(enum_item
  name: [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ name: [(identifier) (raw_identifier)] @name)*
  [(type_parameters) "{"]) @definition.class

(type_item
  name: [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ name: [(identifier) (raw_identifier)] @name)*
  [(type_parameters) "="]) @definition.type

(const_item
  name: [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ name: [(identifier) (raw_identifier)] @name)*
  ":") @definition.constant

(service_item
  name: [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ name: [(identifier) (raw_identifier)] @name)*) @definition.interface

(layer_item
  name: [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ name: [(identifier) (raw_identifier)] @name)*
  [(parameters) ":" "="]) @definition.class

(bundle_item
  name: [(identifier) (raw_identifier)] @name
  ([(line_comment) (doc_comment) "."]+ name: [(identifier) (raw_identifier)] @name)*
  "=") @definition.constant

; An implementation has no name of its own. It goes by its header, as `Show for User`.
(impl_item trait: (_) @name type: (_) @name) @definition.class
