Plan: add ci.yml + gate-setup.sh, fix tests/ci_gate_workflow.rs fmt, changelog line, check tests named by scope.
Last: fmt fixed, 5/6 ci_gate_workflow tests pass. gate-setup.sh is mode 664; chmod was denied by permission, so gate_setup_is_mode_755 fails. Needs owner/operator to chmod 755.
