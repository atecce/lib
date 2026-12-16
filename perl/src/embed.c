/* Perl's interpreter behind a few plain functions Rust can call: Perl's
 * own API is macros (perlembed, perlcall). Each function sets the
 * interpreter it's given as the thread's: an interpreter is used by one
 * thread at a time. */
#include <EXTERN.h>
#include <perl.h>
#include <stdlib.h>
#include <string.h>

EXTERN_C void boot_DynaLoader(pTHX_ CV *cv);

/* XS modules (POSIX, List::Util) load through DynaLoader. */
static void xs_init(pTHX) {
    newXS("DynaLoader::boot_DynaLoader", boot_DynaLoader, __FILE__);
}

/* Once a process, before any interpreter. */
void pl_init(void) {
    int argc = 0;
    char **argv = NULL, **env = NULL;
    PERL_SYS_INIT3(&argc, &argv, &env);
}

/* An interpreter whose @INC starts with `inc`; NULL if it doesn't start. */
void *pl_new(const char *inc) {
    PerlInterpreter *my_perl = perl_alloc();
    if (!my_perl) return NULL;
    PERL_SET_CONTEXT(my_perl);
    perl_construct(my_perl);
    PL_exit_flags |= PERL_EXIT_DESTRUCT_END;
    char *args[] = {"", "-I", (char *)inc, "-e", "0"};
    if (perl_parse(my_perl, xs_init, 5, args, NULL) || perl_run(my_perl)) {
        perl_destruct(my_perl);
        perl_free(my_perl);
        return NULL;
    }
    return my_perl;
}

/* A copy of `sv`'s bytes (its length in `*len`), or NULL when it's undef. */
static char *copy(pTHX_ SV *sv, size_t *len) {
    *len = 0;
    if (!SvOK(sv)) return NULL;
    STRLEN n;
    const char *s = SvPV(sv, n);
    char *out = malloc(n + 1);
    memcpy(out, s, n);
    out[n] = 0;
    *len = n;
    return out;
}

/* Evaluates `code` as a string: its value, or (`*failed` set) its error. */
char *pl_eval(void *p, const char *code, int *failed, size_t *len) {
    PerlInterpreter *my_perl = p;
    PERL_SET_CONTEXT(my_perl);
    SV *result = eval_pv(code, FALSE);
    *failed = SvTRUE(ERRSV);
    return copy(aTHX_ *failed ? ERRSV : result, len);
}

/* Calls the sub `name` with `n` arguments (bytes, `lens` long) in scalar
 * context: its value (`*len` long), or (`*failed` set) the error it died
 * with. */
char *pl_call(void *p, const char *name, const char **args, const size_t *lens, int n, int *failed, size_t *len) {
    PerlInterpreter *my_perl = p;
    PERL_SET_CONTEXT(my_perl);
    dSP;
    ENTER;
    SAVETMPS;
    PUSHMARK(SP);
    for (int i = 0; i < n; i++) XPUSHs(sv_2mortal(newSVpvn(args[i], lens[i])));
    PUTBACK;
    int count = call_pv(name, G_SCALAR | G_EVAL);
    SPAGAIN;
    SV *result = count > 0 ? POPs : &PL_sv_undef;
    *failed = SvTRUE(ERRSV);
    char *out = copy(aTHX_ *failed ? ERRSV : result, len);
    PUTBACK;
    FREETMPS;
    LEAVE;
    return out;
}

void pl_free_string(char *s) { free(s); }

void pl_destroy(void *p) {
    PerlInterpreter *my_perl = p;
    PERL_SET_CONTEXT(my_perl);
    perl_destruct(my_perl);
    perl_free(my_perl);
}
