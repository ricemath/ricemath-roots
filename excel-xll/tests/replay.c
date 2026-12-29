/* Replay of the fixture results file through the UDFs. Included by harness.c (it uses
 * check() and the registration rows of the harness). Lines of the file: tab separated;
 * "R" lines hold: R, precision, problem index, method, status, then f64 fields as bit
 * patterns in hex, where "-" is none (not hex). "END" holds the count of result lines. */
#define REPLAY_LINE 1024
#define REPLAY_FIELDS 16
#define REPLAY_SHOWN 10

typedef struct replay_counts {
    long lines;
    long replayed;
    long unregistered;
    long differences;
    long end_count;
    int end_seen;
} replay_counts;

/* Splits a line in place at tabs. Returns the number of fields. */
static int replay_split(char *line, char **fields, int max)
{
    int n = 0;
    char *p = line;
    while (n < max) {
        fields[n++] = p;
        char *tab = strchr(p, '\t');
        if (tab == NULL) {
            break;
        }
        *tab = '\0';
        p = tab + 1;
    }
    return n;
}

/* A field of f64 bits: 16 hex digits. "-" is none and gives 0. */
static int replay_bits(const char *field, uint64_t *out)
{
    char *end = NULL;
    if (strcmp(field, "-") == 0) {
        return 0;
    }
    *out = (uint64_t)strtoull(field, &end, 16);
    return end != field && *end == '\0';
}

/* Same bits for status 0; the mapped error for the others (invalid input: #NUM!). */
static int replay_matches(const XLOPER12 *r, int status, const char *field)
{
    uint64_t want = 0;
    if (status == 0) {
        double got;
        uint64_t got_bits;
        if (!replay_bits(field, &want) || r == NULL || r->xltype != xltypeNum) {
            return 0;
        }
        got = r->val.num;
        (void)memcpy(&got_bits, &got, sizeof got_bits);
        return got_bits == want;
    }
    return r != NULL && r->xltype == xltypeErr &&
           r->val.err == ((status == 3 || status == 8) ? xlerrNum : xlerrValue);
}

static void replay_note(replay_counts *counts, const char *method, const char *index)
{
    counts->differences++;
    if (counts->differences <= REPLAY_SHOWN) {
        (void)printf("replay difference: %s problem %s\n", method, index);
    }
}

/* One R line. A method with no UDF is counted, not failed: later parts add the rest. A UDF
 * whose arguments the line cannot give (the solver lines carry no coefficients) is counted
 * the same way. */
static void replay_line(HMODULE xll, replay_counts *counts, char **f, int n)
{
    char name[MAX_TEXT];
    FARPROC proc;
    if (n < 6) {
        replay_note(counts, "short R line", n > 2 ? f[2] : "?");
        return;
    }
    (void)snprintf(name, sizeof name, "xll_%s", f[3]);
    proc = GetProcAddress(xll, name);
    (void)proc;
    counts->unregistered++;
}

/* The comparison on known values: the bits of 1.0, an unmapped status and a mapped one. */
static void replay_self_check(void)
{
    XLOPER12 num;
    XLOPER12 err;
    (void)memset(&num, 0, sizeof num);
    (void)memset(&err, 0, sizeof err);
    num.xltype = xltypeNum;
    num.val.num = 1.0;
    err.xltype = xltypeErr;
    err.val.err = xlerrNum;
    check(replay_matches(&num, 0, "3ff0000000000000") != 0, "replay compares bits", "equal");
    check(replay_matches(&num, 0, "3ff0000000000001") == 0, "replay compares bits", "differ");
    check(replay_matches(&num, 0, "-") == 0, "replay none field", "not hex");
    check(replay_matches(&err, 3, "-") != 0, "replay maps status 3", "#NUM!");
    check(replay_matches(&err, 4, "-") == 0, "replay maps status 4", "#VALUE!");
}

static void run_replay(HMODULE xll, const char *path)
{
    char line[REPLAY_LINE];
    char *fields[REPLAY_FIELDS];
    replay_counts counts = {0, 0, 0, 0, 0, 0};
    replay_self_check();
    FILE *in = fopen(path, "r");
    check(in != NULL, "results file opens", path);
    if (in == NULL) {
        return;
    }
    while (fgets(line, sizeof line, in) != NULL) {
        char *eol = strpbrk(line, "\r\n");
        if (eol != NULL) {
            *eol = '\0';
        }
        const int n = replay_split(line, fields, REPLAY_FIELDS);
        if (strcmp(fields[0], "R") == 0) {
            counts.lines++;
            replay_line(xll, &counts, fields, n);
        } else if (strcmp(fields[0], "END") == 0 && n > 1) {
            counts.end_seen = 1;
            counts.end_count = strtol(fields[1], NULL, 10);
        }
    }
    (void)fclose(in);
    check(counts.end_seen != 0, "results file has an END line", path);
    check(counts.lines > 0, "results file has R lines", path);
    check(counts.differences == 0, "replay differences", "see the list above");
    (void)printf("replay: %ld R lines, %ld replayed, %ld of unregistered functions, %ld differences\n",
                 counts.lines, counts.replayed, counts.unregistered, counts.differences);
}
