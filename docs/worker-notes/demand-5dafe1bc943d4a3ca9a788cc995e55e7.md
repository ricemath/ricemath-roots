# Worker notes demand-5dafe1bc943d4a3ca9a788cc995e55e7

- Task: pin actions/setup-python in .github/workflows/wheels.yml to v7.1.0 (node24) commit 6d4fd22b20465ccc0f7354476588e8df7c9ca0e0.
- Grep found the old pin only at wheels.yml:76. No other file in the repo contains it.
- Plan: edit that one line with Edit, check the with: values stay, grep for the old id, run tools/gate.sh.
