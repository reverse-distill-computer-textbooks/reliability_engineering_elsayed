# Reproducible reliability labs

- **runs** counts independent component outcomes that avoid a consecutive failure run. Component i fails in w_i of three equally likely states. The DP retains only the trailing run length of each prefix that has not yet failed; a separate enumeration checks complete outcomes. The successful count is divided by 3^n. This models noncircular layouts; the last and first components are not adjacent.
- **replacement** compares tail-sum and lifetime-enumeration calculations for discrete age replacement. A unit with lifetime t is preventively replaced if t is at least the planned age a (the tie convention); otherwise it is replaced on failure. The ratio of expected cost to expected cycle duration models long-run cost per time under iid cycles. Integer weights cancel from the ratio; no distribution-fitting or policy-validity claim follows from the tests.

Run from this directory:

```sh
set -e
for lab in runs replacement; do
  python3 "$lab.py" > "/tmp/els-$lab-python.txt"
  rustc --edition=2021 -D warnings "$lab.rs" -o "/tmp/els-$lab"
  "/tmp/els-$lab" > "/tmp/els-$lab-rust.txt"
  diff -u "/tmp/els-$lab-python.txt" "/tmp/els-$lab-rust.txt"
  cat "/tmp/els-$lab-rust.txt"
done
```
