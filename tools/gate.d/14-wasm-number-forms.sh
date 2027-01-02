# Number forms of the JavaScript package: the list of its forms agrees with the list and the types.
step "Number forms: JavaScript package"
python3 -I tools/gen_wasm_number_forms.py --check
node --test wasm/tests/number-forms-list.mjs
