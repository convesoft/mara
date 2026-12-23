; Mara's tags query for tree-sitter-html, which has none of its own: each element is a declaration
; with the name of its tag. Scripts and styles are elements of kinds of their own.

(element
  [(start_tag (tag_name) @name) (self_closing_tag (tag_name) @name)]) @definition.element

(script_element (start_tag (tag_name) @name)) @definition.element

(style_element (start_tag (tag_name) @name)) @definition.element
