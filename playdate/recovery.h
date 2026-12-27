/* Shared by the two host fixtures only. A schedule names calls, not just disk
   states, so skipping a probe or missing a cut cannot silently reduce coverage. */
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum version { EMPTY, PRIOR, NEW_SAVE, RETRY };
typedef struct {
    enum version write; /* EMPTY for restart and Continue */
    enum version want;
    const char *ops;
    int cut;            /* -1 to finish */
} attempt;
static attempt active;
static int position;
enum { TRACE_SIZE = 16, CUT = 9, MISMATCH = 2 };
static char *observed; /* shared with the host child */
static void power_off(int status);
static void start_disk(bool replace, enum version initial);
static bool run_attempt(attempt a);

static void boundary(char op) {
    if (!active.ops) return;
    observed[position] = op;
    if (active.ops[position] != op) power_off(MISMATCH);
    if (position++ == active.cut) power_off(CUT);
}

static char move_op(const char *from) {
    return !strcmp(from, "new.tmp") ? 'I' : !strcmp(from, "old.tmp") ? 'R' : 'B';
}

/* W open scratch, D write, H halfway, C close, I install, U unlink,
   B back up, S stat, R repair, O open journey, L read, E return. */
static const char direct[] = "WDHCIE", swap[] = "WDHCIUBIUE";
static const char available_ops[] = "SSOLCE", repair[] = "SRSSOLCE", absent[] = "SRE";
static const char *save_ops(bool replace, enum version v) {
    return replace || v == EMPTY ? direct : swap;
}

typedef struct {
    bool replace;
    enum version initial;
    attempt steps[6];
    int count;
} history;

static void append(history *h, enum version write, int cut) {
    enum version want = h->count ? h->steps[h->count - 1].want : h->initial;
    const char *ops;
    if (write) {
        ops = save_ops(h->replace, want);
        /* The last install in either path publishes. Only a cut before
           the second install leaves the prior version under its other name. */
        if (cut < 0 || cut > strrchr(ops, 'I') - ops) want = write;
    } else {
        attempt prev = h->steps[h->count - 1];
        bool gap = (prev.ops == swap && prev.cut == strrchr(swap, 'I') - swap) ||
                   (prev.ops == repair && prev.cut >= 0 && prev.cut <= strchr(repair, 'R') - repair);
        ops = gap ? repair : want ? available_ops : absent;
    }
    h->steps[h->count++] = (attempt){write, want, ops, cut};
}

/* Exhaustive shrinking: retain the least failing prefix across the entire
   bounded language, including zero and one cut controls. */
static int best_cuts, best_length;
static char failed[TRACE_SIZE];
static history best;
static void check_history(history h) {
    start_disk(h.replace, h.initial);
    int cuts = 0, length = 0;
    for (int i = 0; i < h.count; i++) {
        attempt a = h.steps[i];
        memset(observed, 0, TRACE_SIZE);
        bool ok = run_attempt(a);
        length += (int)strlen(observed);
        if (!ok) {
            if (!best.count || cuts < best_cuts || (cuts == best_cuts && length < best_length)) {
                best = h;
                best.count = i + 1;
                best_cuts = cuts;
                best_length = length;
                strcpy(failed, observed);
            }
            return;
        }
        cuts += a.cut >= 0;
    }
}

/* SaveRecovery.dfy L1-L5. Independent expectations at the cut itself and
   at return. Use the same real operations as the exhaustive schedules.
   HALF is the first half of NEW_SAVE, never a recovery source. */
enum { HALF = RETRY + 1 };
static bool slot_is(const char *name, int expected);

static void mirror(const char *law, enum version write, const char *ops, int cut,
                   enum version j, int n, enum version o) {
    memset(observed, 0, TRACE_SIZE);
    if (!run_attempt((attempt){write, j, ops, cut}) ||
        !slot_is("journey.json", j) || !slot_is("new.tmp", n) || !slot_is("old.tmp", o)) {
        fprintf(stderr, "mirror failed %s [%s] cut=%d observed [%s] expected J/N/O=%d/%d/%d\n",
                law, ops, cut, observed, j, n, o);
        exit(1);
    }
}

static void mirrors(const char *shell, bool replace) {
    const char *law = "L1 torn first save";
    start_disk(replace, EMPTY);
    mirror(law, NEW_SAVE, direct, 2, EMPTY, HALF, EMPTY); // WD|H
    mirror(law, EMPTY, absent, -1, EMPTY, HALF, EMPTY);

    start_disk(replace, PRIOR);
    if (replace) {
        law = "L2 replacement before return";
        mirror(law, NEW_SAVE, direct, 5, NEW_SAVE, EMPTY, EMPTY); // WDHCI|E
        mirror(law, EMPTY, available_ops, -1, NEW_SAVE, EMPTY, EMPTY);
    } else {
        law = "L2 collision";
        mirror(law, NEW_SAVE, swap, 5, PRIOR, NEW_SAVE, EMPTY); // WDHCI|U
        mirror(law, EMPTY, available_ops, -1, PRIOR, NEW_SAVE, EMPTY);

        law = "L2 publication before cleanup";
        start_disk(false, PRIOR);
        mirror(law, NEW_SAVE, swap, 8, NEW_SAVE, EMPTY, PRIOR); // WDHCIUBI|U
        mirror(law, EMPTY, available_ops, -1, NEW_SAVE, EMPTY, PRIOR);

        for (int repaired = 0; repaired <= 1; repaired++) {
            law = repaired ? "L3 cut after repair" : "L3 cut before repair";
            start_disk(false, PRIOR);
            mirror(law, NEW_SAVE, swap, 7, EMPTY, NEW_SAVE, PRIOR); // WDHCIUB|I
            mirror(law, EMPTY, repair, 1 + repaired, repaired ? PRIOR : EMPTY,
                   NEW_SAVE, repaired ? EMPTY : PRIOR); // S|R or SR|S
            mirror(law, EMPTY, repaired ? available_ops : repair, -1, PRIOR, NEW_SAVE, EMPTY);
        }
    }

    law = "L4/L5 interrupted retry then fresh save";
    start_disk(replace, PRIOR);
    const char *ops = save_ops(replace, PRIOR);
    mirror(law, NEW_SAVE, ops, 4, PRIOR, NEW_SAVE, EMPTY); // WDHC|I
    mirror(law, EMPTY, available_ops, -1, PRIOR, NEW_SAVE, EMPTY);
    mirror(law, RETRY, ops, replace ? 5 : 8, RETRY, EMPTY, replace ? EMPTY : PRIOR);
    mirror(law, EMPTY, available_ops, -1, RETRY, EMPTY, replace ? EMPTY : PRIOR);
    mirror(law, NEW_SAVE, ops, -1, NEW_SAVE, EMPTY, EMPTY);
    mirror(law, EMPTY, available_ops, -1, NEW_SAVE, EMPTY, EMPTY);
    printf("%s %s mirrors passed: torn, %s, interrupted retry and fresh save\n",
           shell, replace ? "replace" : "refuse",
           replace ? "replacement" : "collision, stale backup, both repair cuts");
}

static int schedules(const char *shell, bool replace) {
    int controls = 0, restarts = 0, retries = 0;
    for (enum version initial = EMPTY; initial <= PRIOR; initial++) {
        history root = {.replace = replace, .initial = initial};
        const char *ops = save_ops(replace, initial);
        for (int first = -1; first < (int)strlen(ops); first++) {
            history h = root;
            append(&h, NEW_SAVE, first);
            append(&h, EMPTY, -1);
            history control = h;
            append(&control, RETRY, -1);
            append(&control, EMPTY, -1);
            check_history(control);
            controls++;
            if (first < 0) continue;
            for (int second = 0; h.steps[1].ops[second]; second++) {
                history r = h;
                r.steps[1].cut = second;
                append(&r, EMPTY, -1);
                append(&r, RETRY, -1);
                append(&r, EMPTY, -1);
                check_history(r);
                restarts++;
            }
            const char *retry = save_ops(replace, h.steps[1].want);
            for (int second = 0; retry[second]; second++) {
                history r = h;
                append(&r, RETRY, second);
                append(&r, EMPTY, -1);
                append(&r, r.steps[2].want == RETRY ? NEW_SAVE : RETRY, -1);
                append(&r, EMPTY, -1);
                check_history(r);
                retries++;
            }
        }
    }
    printf("%s %s: controls=%d recovery-cuts=%d retry-cuts=%d\n",
           shell, replace ? "replace" : "refuse", controls, restarts, retries);
    if (!best.count) return 0;
    fprintf(stderr, "minimal failure (%s %s, %s start, | cuts before next operation):",
            shell, replace ? "replace" : "refuse", best.initial ? "prior" : "empty");
    for (int i = 0; i < best.count; i++) {
        attempt a = best.steps[i];
        fprintf(stderr, " %s[%.*s%s%s] want=%d", a.write ? (a.write == RETRY ? "retry" : "save") : "restart",
                a.cut, a.ops, a.cut < 0 ? "" : "|", a.cut < 0 ? "" : a.ops + a.cut, a.want);
    }
    fprintf(stderr, " (failed attempt observed [%s])\n", failed);
    return 1;
}

static int recovery_cases(const char *shell, bool replace) {
    /* Keep the minimal failing prefix even when a named mirror also fails. */
    int failed_schedule = schedules(shell, replace);
    mirrors(shell, replace);
    return failed_schedule;
}
