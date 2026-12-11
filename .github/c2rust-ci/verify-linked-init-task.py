#!/usr/bin/env python3
"""Compare kernel task initializers, their relocation identities and final values."""
from link_elf import evidence_cli, require


def compare_data(row, native, mixed):
    name = row["name"]
    left, right = row["native"], row["mixed"]
    require(left["normalized_sha256"] == right["normalized_sha256"],
            f"{name}: initializer bytes differ outside pointer slots")
    nrel = {r["offset"]: r for r in left["relocations"]}
    rrel = {r["offset"]: r for r in right["relocations"]}
    require(nrel and nrel.keys() == rrel.keys(), f"{name}: initializer pointer offsets differ or are empty")
    stack_offsets = []
    comparisons = []
    for offset, n in nrel.items():
        r = rrel[offset]
        ns, rs = n["anchor"], r["anchor"]
        status = "unresolved"
        if ns and ns == rs:
            require(n["anchor_addend"] == r["anchor_addend"],
                    f"{name}+{offset:#x}: {ns} initializer addends differ")
            status = "same-named-target"
        elif ns and rs:
            # Local symbols can be renamed, and several symbols can alias a
            # single address. Compare identities in a common address space.
            for image in (native, mixed):
                naddr = image.address(ns, n["binding"])
                raddr = image.address(rs, r["binding"])
                if naddr is not None and raddr is not None:
                    require(naddr + n["anchor_addend"] == raddr + r["anchor_addend"],
                            f"{name}+{offset:#x}: initializer targets {ns} and {rs} differ")
                    status = "equivalent-aliased-target"
            if status == "unresolved":
                require(not (n["binding"] and r["binding"]),
                        f"{name}+{offset:#x}: different external initializer symbols {ns} and {rs}")
        if ns == "__top_init_kernel_stack" and n["anchor_addend"] == 0:
            require(rs == ns and r["anchor_addend"] == 0 and n["status"] == r["status"] == "checked",
                    f"{name}+{offset:#x}: stack pointer was not verified in both images")
            stack_offsets.append(offset)
        comparisons.append({"offset": offset, "status": status})
    if name == "init_task":
        require(len(stack_offsets) == 1, f"{name}: expected exactly one initial stack relocation")
    row["pointer_comparisons"] = comparisons
    row["classification"] = ("matching-initializer-with-unresolved-pointers"
                             if any(c["status"] == "unresolved" for c in comparisons)
                             or any(r["status"] != "checked" for r in (*nrel.values(), *rrel.values()))
                             else "matching-initializer")


if __name__ == "__main__":
    raise SystemExit(evidence_cli(__doc__, 1, compare_data))
