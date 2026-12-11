#!/usr/bin/env python3
"""Check exact ELF function extents in the native and mixed kernel links."""
from link_elf import function_cli

if __name__ == "__main__":
    raise SystemExit(function_cli())
