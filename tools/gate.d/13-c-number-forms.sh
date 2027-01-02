# Number forms of the C library: the list of the C forms agrees with the list and the header.
step "Number forms: C library"
python3 -I tools/gen_c_number_forms.py --check
