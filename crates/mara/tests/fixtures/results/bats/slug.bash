#!/usr/bin/env bash
# Prints its arguments as one lowercase word, joined with `-`.
IFS=-
words="$*"
[[ -n $words ]] && echo "${words,,}"
