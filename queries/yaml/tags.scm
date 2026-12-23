; The declarations of a YAML file, which own its comment markers. The grammar has no `tags.scm`.

; A key of a block mapping, such as a job of a GitHub Actions workflow.
(block_mapping_pair
  key: (flow_node [(plain_scalar) (double_quote_scalar) (single_quote_scalar)] @name)) @definition.key

; An item of a block sequence whose mapping has a `name`, such as a named step.
(block_sequence_item
  (block_node
    (block_mapping
      (block_mapping_pair
        key: (flow_node (plain_scalar) @_key)
        value: (flow_node [(plain_scalar) (double_quote_scalar) (single_quote_scalar)] @name))))
  (#eq? @_key "name")) @definition.item
