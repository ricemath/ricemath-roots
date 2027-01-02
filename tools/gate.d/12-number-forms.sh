# Number forms: the list of each module and the generated forms agree with the code.
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
