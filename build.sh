#!/bin/sh
export "SOURCE_DATE_EPOCH=$(git log -1 --pretty=%ct)"
exec cargo build "$@"
