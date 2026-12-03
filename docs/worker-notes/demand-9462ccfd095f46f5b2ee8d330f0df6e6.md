I will inspect the repository plan and gate configuration within the assigned checkout.
I will make required tools and targets fail clearly when absent and align any existing CI workflow with the gate.
I will prove the missing-target failure with a focused test, then run the declared gate.
Task scope is tools/gate.sh and existing workflow files, plus this required work record.
The workflow already calls the gate; the gate contains optional target/tool branches across all language checks. I will add mandatory prerequisite helpers, a Node regression self-test inside the allowed gate file, and remove log-file validation from CI.
The Node missing-target regression failed before implementation and now passes for all three required targets. The updated full gate fails immediately with a clear missing thumbv7em-none-eabihf error: this checkout has only the host Rust target. I am checking tool failure coverage and final diff; no environment installation or network changes are authorized.
