## 5111996925 crates/feature-cam/src/lib.rs:210



**<picture><img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="16" height="16" align="absmiddle" alt=""></picture> Minor** · **Functional Correctness** · **Quick win**

**Use the degree symbol for both angles.**

`RollerCutsProfile` now displays the roller angle with `°`, but the profile angle still uses `deg` on line 211. Replace that second unit too.

Based on learnings, “Text shows the sign itself,” including `°`.





