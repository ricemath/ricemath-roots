Plan: resolve conflict in tools/check_pages.py, then scrub the 18 named lines (spec/, src/ comments, docs/validation), add tools/check_user_text.py + gate step.
- resolved tools/check_pages.py conflict (base structure + HEAD link list); self-test ok
- applied 18-line edits (spec, docs/validation by hand, src comments). next: check tool + gate step
- added check_user_text gate step; running check_specs + validation_pages test
- full gate running (log work/target/gate.log); waiting for EXIT line
