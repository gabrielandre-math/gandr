/* ------------------------------------------------------------------------
 * Apoio do Gandr para o C gerado (vai inteiro no começo de cada arquivo).
 *
 * Tipos:   inteiro -> int64_t   real -> double   lógico -> bool
 *          caractere -> gd_car (código Unicode)  texto -> gd_texto (UTF-8)
 *          vetor -> gd_vetor * (elementos em gd_cel, uma união de 8 bytes)
 *
 * Os erros de execução saem como no Gandr (código, mensagem e posição) e
 * terminam o programa com o código 2. Textos e vetores nunca são liberados:
 * o C gerado serve para programas que rodam e terminam.
 * ------------------------------------------------------------------------ */
#include <errno.h>
#include <inttypes.h>
#include <math.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
__declspec(dllimport) int __stdcall SetConsoleOutputCP(unsigned int);
#endif

/* nem todo programa usa todas as funções de apoio */
#if defined(__GNUC__) || defined(__clang__)
#define GD_APOIO static __attribute__((unused))
#else
#define GD_APOIO static
#endif

typedef const char *gd_texto;
typedef uint32_t gd_car;
typedef struct gd_vetor gd_vetor;
typedef union {
    int64_t i;
    double r;
    bool l;
    gd_car c;
    gd_texto t;
    gd_vetor *v;
    void *o;
} gd_cel;
struct gd_vetor {
    int64_t n, cap;
    gd_cel *d;
};

/* No Windows, a saída sai em UTF-8 e sem trocar \n por \r\n, como no Gandr. */
GD_APOIO void gd_comecar(void) {
#ifdef _WIN32
    _setmode(_fileno(stdout), _O_BINARY);
    _setmode(_fileno(stderr), _O_BINARY);
    SetConsoleOutputCP(65001);
#endif
}

/* ----- erros ----- */

GD_APOIO void gd_falhar(const char *codigo, const char *onde, const char *formato, ...) {
    va_list args;
    fflush(stdout);
    fprintf(stderr, "erro[%s]: ", codigo);
    va_start(args, formato);
    vfprintf(stderr, formato, args);
    va_end(args);
    fprintf(stderr, "\n --> %s\n", onde);
    exit(2);
}

GD_APOIO void *gd_memoria(size_t n) {
    void *p = malloc(n ? n : 1);
    if (!p) {
        gd_falhar("E3099", "(memória)", "acabou a memória");
    }
    return p;
}

GD_APOIO void *gd_aumentar(void *p, size_t n) {
    void *q = realloc(p, n ? n : 1);
    if (!q) {
        gd_falhar("E3099", "(memória)", "acabou a memória");
    }
    return q;
}

/* ----- objetos ----- */

/* o começo de todo objeto: a classe dele e a ordem de criação */
typedef struct {
    int classe;
    int64_t numero;
} gd_objeto;

GD_APOIO void *gd_objeto_novo(size_t tamanho, int classe) {
    static int64_t criados = 0;
    gd_objeto *o = gd_memoria(tamanho);
    memset(o, 0, tamanho);
    o->classe = classe;
    o->numero = ++criados;
    return o;
}

/* o próprio objeto, ou o erro de usar `nome` num valor nulo */
GD_APOIO void *gd_objeto_vivo(const void *x, const char *nome, const char *onde) {
    if (!x) {
        if (nome) gd_falhar("E3010", onde, "o valor é nulo; não dá para usar `%s`", nome);
        gd_falhar("E3010", onde, "o valor é nulo");
    }
    return (void *)x;
}

#define GD_OBJ(classe, x, nome, onde) ((classe *)gd_objeto_vivo((x), (nome), (onde)))

/* ----- inteiros (com a conferência de estouro do Gandr) ----- */

GD_APOIO void gd_estouro(const char *onde) {
    gd_falhar("E3001", onde, "estouro de inteiro: o resultado não cabe em 64 bits");
}

GD_APOIO int64_t gd_soma_i(int64_t a, int64_t b, const char *onde) {
    if ((b > 0 && a > INT64_MAX - b) || (b < 0 && a < INT64_MIN - b)) gd_estouro(onde);
    return a + b;
}

GD_APOIO int64_t gd_sub_i(int64_t a, int64_t b, const char *onde) {
    if ((b < 0 && a > INT64_MAX + b) || (b > 0 && a < INT64_MIN + b)) gd_estouro(onde);
    return a - b;
}

GD_APOIO int64_t gd_mul_i(int64_t a, int64_t b, const char *onde) {
    if (a == 0 || b == 0) return 0;
    if ((a == -1 && b == INT64_MIN) || (b == -1 && a == INT64_MIN)) gd_estouro(onde);
    if (a > 0 ? (b > 0 ? a > INT64_MAX / b : b < INT64_MIN / a)
              : (b > 0 ? a < INT64_MIN / b : a < INT64_MAX / b)) {
        gd_estouro(onde);
    }
    return a * b;
}

GD_APOIO int64_t gd_neg_i(int64_t a, const char *onde) {
    if (a == INT64_MIN) gd_estouro(onde);
    return -a;
}

GD_APOIO void gd_divisao_por_zero(const char *onde) {
    gd_falhar("E3002", onde, "divisão por zero");
}

GD_APOIO int64_t gd_divint_i(int64_t a, int64_t b, const char *onde) {
    if (b == 0) gd_divisao_por_zero(onde);
    if (a == INT64_MIN && b == -1) gd_estouro(onde);
    return a / b;
}

GD_APOIO int64_t gd_resto_i(int64_t a, int64_t b, const char *onde) {
    if (b == 0) gd_divisao_por_zero(onde);
    if (b == -1) return 0;
    return a % b;
}

GD_APOIO int64_t gd_pot_i(int64_t base, int64_t exp, const char *onde) {
    int64_t r = 1;
    if (exp < 0) gd_falhar("E3004", onde, "expoente negativo em potência de inteiros");
    while (exp > 0) {
        if (exp & 1) r = gd_mul_i(r, base, onde);
        exp >>= 1;
        if (exp > 0) base = gd_mul_i(base, base, onde);
    }
    return r;
}

GD_APOIO void gd_casas(int64_t n, const char *onde) {
    if (n < 0 || n > 63) gd_falhar("E3001", onde, "não dá para deslocar %lld casas: o inteiro tem 64 bits", (long long)n);
}

GD_APOIO int64_t gd_desl_esq(int64_t a, int64_t b, const char *onde) {
    gd_casas(b, onde);
    return (int64_t)((uint64_t)a << b);
}

GD_APOIO int64_t gd_desl_dir(int64_t a, int64_t b, const char *onde) {
    gd_casas(b, onde);
    return a >> b;
}

/* avança o contador de um `para`; num estouro o laço acaba, como no Gandr */
GD_APOIO bool gd_para_segue(int64_t *contador, int64_t passo) {
    if ((passo > 0 && *contador > INT64_MAX - passo) || (passo < 0 && *contador < INT64_MIN - passo)) {
        return false;
    }
    *contador += passo;
    return true;
}

GD_APOIO int64_t gd_abs_i(int64_t a, const char *onde) {
    return a < 0 ? gd_neg_i(a, onde) : a;
}

GD_APOIO int64_t gd_maior_i(int64_t a, int64_t b) { return a >= b ? a : b; }
GD_APOIO int64_t gd_menor_i(int64_t a, int64_t b) { return a <= b ? a : b; }

/* ----- reais ----- */

GD_APOIO double gd_maior_r(double a, double b) { return a >= b ? a : b; }
GD_APOIO double gd_menor_r(double a, double b) { return a <= b ? a : b; }

GD_APOIO double gd_div_r(double a, double b, const char *onde) {
    if (b == 0.0) gd_divisao_por_zero(onde);
    return a / b;
}

GD_APOIO double gd_resto_r(double a, double b, const char *onde) {
    if (b == 0.0) gd_divisao_por_zero(onde);
    return fmod(a, b);
}

GD_APOIO double gd_raiz(double x, const char *onde) {
    if (x < 0) gd_falhar("E3003", onde, "raiz de número negativo");
    return sqrt(x);
}

GD_APOIO int64_t gd_real_para_inteiro(double x, const char *onde) {
    if (isnan(x) || x >= 9223372036854775808.0 || x < -9223372036854775808.0) {
        gd_falhar("E3003", onde, "o real não cabe num inteiro");
    }
    return (int64_t)x;
}

/* ----- tipos com tamanho (int, short, byte, float...) ----- */

GD_APOIO int64_t gd_faixa_i(int64_t v, int64_t lo, int64_t hi, const char *tipo, const char *onde) {
    if (v < lo || v > hi) {
        gd_falhar("E3026", onde, "estouro: %lld não cabe em %s (%lld a %lld)", (long long)v, tipo,
                  (long long)lo, (long long)hi);
    }
    return v;
}

GD_APOIO double gd_faixa_f(double v, const char *onde) {
    if (isfinite(v) && fabs(v) > 3.4028234663852886e38) {
        gd_falhar("E3026", onde, "estouro: %g não cabe em float (até cerca de 3.4e38)", v);
    }
    return v;
}

/* Confere cada elemento de um vetor (e dos vetores dentro dele). */
GD_APOIO gd_vetor *gd_faixa_v(gd_vetor *v, int profundidade, int real, int64_t lo, int64_t hi,
                              const char *tipo, const char *onde) {
    int64_t k;
    for (k = 0; k < v->n; k++) {
        if (profundidade > 1) {
            gd_faixa_v(v->d[k].v, profundidade - 1, real, lo, hi, tipo, onde);
        } else if (real) {
            gd_faixa_f(v->d[k].r, onde);
        } else {
            gd_faixa_i(v->d[k].i, lo, hi, tipo, onde);
        }
    }
    return v;
}

/* ----- textos ----- */

typedef struct {
    char *d;
    size_t n, cap;
} gd_buf;

GD_APOIO void gd_buf_bytes(gd_buf *b, const char *s, size_t n) {
    if (b->n + n + 1 > b->cap) {
        b->cap = (b->n + n + 1) * 2;
        b->d = gd_aumentar(b->d, b->cap);
    }
    memcpy(b->d + b->n, s, n);
    b->n += n;
    b->d[b->n] = 0;
}

GD_APOIO void gd_buf_txt(gd_buf *b, gd_texto s) {
    gd_buf_bytes(b, s, strlen(s));
}

GD_APOIO gd_texto gd_buf_fim(gd_buf *b) {
    if (!b->d) return "";
    return b->d;
}

/* junta as partes de um texto com ${...} */
GD_APOIO gd_texto gd_juntar(int64_t n, const gd_texto *partes) {
    gd_buf b = {0};
    int64_t i;
    for (i = 0; i < n; i++) gd_buf_txt(&b, partes[i]);
    return gd_buf_fim(&b);
}

GD_APOIO gd_texto gd_copia(const char *s) {
    size_t n = strlen(s);
    char *c = gd_memoria(n + 1);
    memcpy(c, s, n + 1);
    return c;
}

GD_APOIO gd_texto gd_concat(gd_texto a, gd_texto b) {
    size_t na = strlen(a), nb = strlen(b);
    char *c = gd_memoria(na + nb + 1);
    memcpy(c, a, na);
    memcpy(c + na, b, nb + 1);
    return c;
}

GD_APOIO bool gd_texto_igual(gd_texto a, gd_texto b) {
    return strcmp(a, b) == 0;
}

GD_APOIO gd_car gd_utf8_ler(const char **p) {
    const unsigned char *s = (const unsigned char *)*p;
    gd_car c = s[0];
    int n = 0;
    if (c >= 0xF0) {
        c &= 0x07;
        n = 3;
    } else if (c >= 0xE0) {
        c &= 0x0F;
        n = 2;
    } else if (c >= 0xC0) {
        c &= 0x1F;
        n = 1;
    }
    s++;
    while (n-- > 0 && (*s & 0xC0) == 0x80) {
        c = (c << 6) | (*s & 0x3F);
        s++;
    }
    *p = (const char *)s;
    return c;
}

/* Marca que se junta à letra anterior: acento solto, tom de pele, variação de
 * emoji. Cobre o que aparece em texto de aula, não a tabela inteira do Unicode. */
GD_APOIO bool gd_junta(gd_car c) {
    return (c >= 0x300 && c <= 0x36F) || (c >= 0x1AB0 && c <= 0x1AFF) || (c >= 0x1DC0 && c <= 0x1DFF)
        || (c >= 0x20D0 && c <= 0x20FF) || (c >= 0xFE00 && c <= 0xFE0F) || (c >= 0x1F3FB && c <= 0x1F3FF)
        || (c >= 0xE0020 && c <= 0xE007F) || c == 0x200D;
}

/* anda uma letra como o leitor a vê: `é` com acento solto e um emoji de família são uma só */
GD_APOIO void gd_pular_letra(const char **p) {
    gd_car antes = gd_utf8_ler(p);
    bool bandeira = antes >= 0x1F1E6 && antes <= 0x1F1FF;
    if (antes == '\r' && **p == '\n') {
        (*p)++;
        return;
    }
    while (**p) {
        const char *q = *p;
        gd_car c = gd_utf8_ler(&q);
        if (gd_junta(c) || (antes == 0x200D && c >= 0x2190)) {
            *p = q;
        } else if (bandeira && c >= 0x1F1E6 && c <= 0x1F1FF) {
            bandeira = false;
            *p = q;
        } else {
            return;
        }
        antes = c;
    }
}

/* letras de um texto em UTF-8 */
GD_APOIO int64_t gd_texto_tamanho(gd_texto t) {
    int64_t n = 0;
    while (*t) {
        gd_pular_letra(&t);
        n++;
    }
    return n;
}

GD_APOIO void gd_buf_car(gd_buf *b, gd_car c) {
    char s[4];
    size_t n;
    if (c < 0x80) {
        s[0] = (char)c;
        n = 1;
    } else if (c < 0x800) {
        s[0] = (char)(0xC0 | (c >> 6));
        s[1] = (char)(0x80 | (c & 0x3F));
        n = 2;
    } else if (c < 0x10000) {
        s[0] = (char)(0xE0 | (c >> 12));
        s[1] = (char)(0x80 | ((c >> 6) & 0x3F));
        s[2] = (char)(0x80 | (c & 0x3F));
        n = 3;
    } else {
        s[0] = (char)(0xF0 | (c >> 18));
        s[1] = (char)(0x80 | ((c >> 12) & 0x3F));
        s[2] = (char)(0x80 | ((c >> 6) & 0x3F));
        s[3] = (char)(0x80 | (c & 0x3F));
        n = 4;
    }
    gd_buf_bytes(b, s, n);
}

GD_APOIO gd_texto gd_car_texto(gd_car c) {
    gd_buf b = {0};
    gd_buf_car(&b, c);
    return gd_buf_fim(&b);
}

GD_APOIO gd_car gd_texto_pos(gd_texto t, int64_t i, const char *onde) {
    int64_t n = gd_texto_tamanho(t);
    const char *p = t;
    if (i < 0 || i >= n) {
        gd_falhar("E3007", onde, "posição %" PRId64 " fora dos limites do texto (%" PRId64 " caracteres)", i, n);
    }
    while (i-- > 0) gd_pular_letra(&p);
    return gd_utf8_ler(&p);
}

/* ----- como o Gandr escreve cada valor ----- */

GD_APOIO gd_texto gd_exibir_i(int64_t n) {
    char b[32];
    snprintf(b, sizeof b, "%" PRId64, n);
    return gd_copia(b);
}

GD_APOIO gd_texto gd_exibir_l(bool l) {
    return l ? "verdadeiro" : "falso";
}

/* o mesmo de exibir_real na máquina do Gandr: o menor número de dígitos que
 * volta ao mesmo real, sem expoente até 23 caracteres */
GD_APOIO gd_texto gd_exibir_r(double r) {
    char e[40], s[400], dig[24];
    int p, k = 0, exp, i, n = 0;
    const char *c;
    if (isnan(r)) return "NaN";
    if (isinf(r)) return r > 0 ? "infinito" : "-infinito";
    if (r == floor(r) && fabs(r) < 1e16) {
        snprintf(s, sizeof s, "%.1f", r);
        return gd_copia(s);
    }
    for (p = 1; p <= 17; p++) {
        snprintf(e, sizeof e, "%.*e", p - 1, r);
        if (strtod(e, NULL) == r) break;
    }
    c = e;
    if (*c == '-') c++;
    for (; *c && *c != 'e'; c++) {
        if (*c >= '0' && *c <= '9') dig[k++] = *c;
    }
    dig[k] = 0;
    exp = atoi(c + 1);
    while (k > 1 && dig[k - 1] == '0') dig[--k] = 0;
    if (r < 0) s[n++] = '-';
    if (exp >= k - 1) {
        for (i = 0; i < k; i++) s[n++] = dig[i];
        for (i = 0; i < exp - (k - 1); i++) s[n++] = '0';
    } else if (exp >= 0) {
        for (i = 0; i < k; i++) {
            s[n++] = dig[i];
            if (i == exp) s[n++] = '.';
        }
    } else {
        s[n++] = '0';
        s[n++] = '.';
        for (i = 0; i < -exp - 1; i++) s[n++] = '0';
        for (i = 0; i < k; i++) s[n++] = dig[i];
    }
    s[n] = 0;
    if (n < 24) {
        if (!strchr(s, '.')) strcat(s, ".0");
        return gd_copia(s);
    }
    n = 0;
    if (r < 0) s[n++] = '-';
    s[n++] = dig[0];
    if (k > 1) {
        s[n++] = '.';
        for (i = 1; i < k; i++) s[n++] = dig[i];
    }
    snprintf(s + n, sizeof s - n, "e%d", exp);
    return gd_copia(s);
}

/* se x cai no meio entre dois números de `casas` casas, como 6.25 com uma. Valem
 * 15 algarismos, como nas planilhas: a média de 2.3 e 2.4 é 2.3499999999999996
 * na base 2, e 2.35 na conta do papel */
GD_APOIO bool gd_no_meio(double x, int casas) {
    char s[40], ultimo = 0;
    int i, n = 0, k = 0, exp;
    x = fabs(x);
    snprintf(s, sizeof s, "%.14e", x);
    exp = atoi(strchr(s, 'e') + 1);
    if (exp + casas + 1 > 14) {
        for (i = 0; i < 17; i++) {
            snprintf(s, sizeof s, "%.*e", i, x);
            if (strtod(s, NULL) == x) break;
        }
        exp = atoi(strchr(s, 'e') + 1);
    }
    for (i = 0; s[i] != 'e'; i++) {
        if (s[i] == '.') continue;
        n++;
        if (s[i] != '0') {
            ultimo = s[i];
            k = n;
        }
    }
    return ultimo == '5' && k - 1 - exp == casas + 1;
}

/* número com casas fixas e vírgula decimal: ${x:.2} e formatar(x, casas: 2). O 5
 * sobe, como na conta do papel: 6.25 dá 6,3 */
GD_APOIO gd_texto gd_formatar_r(double x, int64_t casas) {
    char b[700];
    char *v;
    if (!isfinite(x)) return gd_exibir_r(x);
    if (gd_no_meio(x, (int)casas)) x += copysign(0.5 / pow(10, (double)casas), x);
    snprintf(b, sizeof b, "%.*f", (int)casas, x);
    v = strchr(b, '.');
    if (v) *v = ',';
    return gd_copia(b);
}

/* um texto dentro de um vetor sai entre aspas, com os escapes do Gandr */
GD_APOIO gd_texto gd_citar_t(gd_texto t) {
    gd_buf b = {0};
    char u[16];
    const char *p = t;
    gd_buf_txt(&b, "\"");
    while (*p) {
        gd_car c = gd_utf8_ler(&p);
        switch (c) {
        case '"': gd_buf_txt(&b, "\\\""); break;
        case '\\': gd_buf_txt(&b, "\\\\"); break;
        case '\n': gd_buf_txt(&b, "\\n"); break;
        case '\r': gd_buf_txt(&b, "\\r"); break;
        case '\t': gd_buf_txt(&b, "\\t"); break;
        case 0: gd_buf_txt(&b, "\\0"); break;
        default:
            if (c < 0x20 || c == 0x7F) {
                snprintf(u, sizeof u, "\\u{%x}", (unsigned)c);
                gd_buf_txt(&b, u);
            } else {
                gd_buf_car(&b, c);
            }
        }
    }
    gd_buf_txt(&b, "\"");
    return gd_buf_fim(&b);
}

GD_APOIO gd_texto gd_citar_c(gd_car c) {
    gd_buf b = {0};
    gd_buf_txt(&b, "`");
    gd_buf_car(&b, c);
    gd_buf_txt(&b, "`");
    return gd_buf_fim(&b);
}

/* ----- vetores ----- */

GD_APOIO gd_vetor *gd_vetor_novo(int64_t cap) {
    gd_vetor *v = gd_memoria(sizeof *v);
    v->n = 0;
    v->cap = cap > 4 ? cap : 4;
    v->d = gd_memoria((size_t)v->cap * sizeof(gd_cel));
    return v;
}

GD_APOIO gd_vetor *gd_vetor_de(int64_t n, const gd_cel *itens) {
    gd_vetor *v = gd_vetor_novo(n);
    if (n > 0) memcpy(v->d, itens, (size_t)n * sizeof(gd_cel));
    v->n = n;
    return v;
}

GD_APOIO gd_cel *gd_vetor_pos(gd_vetor *v, int64_t i, const char *onde) {
    if (i < 0 || i >= v->n) {
        if (v->n == 0) {
            gd_falhar("E3007", onde, "posição %" PRId64 " fora dos limites: o vetor está vazio", i);
        }
        gd_falhar("E3007", onde, "posição %" PRId64 " fora dos limites: o vetor tem %" PRId64 " elemento%s (posições 0 a %" PRId64 ")",
                  i, v->n, v->n == 1 ? "" : "s", v->n - 1);
    }
    return &v->d[i];
}

GD_APOIO gd_vetor *gd_vetor_adicionar(gd_vetor *v, gd_cel x) {
    if (v->n == v->cap) {
        v->cap *= 2;
        v->d = gd_aumentar(v->d, (size_t)v->cap * sizeof(gd_cel));
    }
    v->d[v->n++] = x;
    return v;
}

GD_APOIO gd_cel gd_vetor_remover_ultimo(gd_vetor *v, const char *onde) {
    if (v->n == 0) gd_falhar("E3007", onde, "o vetor está vazio: não há último elemento para remover");
    return v->d[--v->n];
}

GD_APOIO gd_cel *gd_vetor_ultimo(gd_vetor *v, const char *onde) {
    if (v->n == 0) gd_falhar("E3007", onde, "o vetor está vazio: não há último elemento");
    return &v->d[v->n - 1];
}

GD_APOIO void gd_vetor_trocar(gd_vetor *v, int64_t i, int64_t j, const char *onde) {
    gd_cel *a = gd_vetor_pos(v, i, onde), *b = gd_vetor_pos(v, j, onde), t = *a;
    *a = *b;
    *b = t;
}

GD_APOIO gd_vetor *gd_vetor_repetido(int64_t n, gd_cel x, const char *onde) {
    gd_vetor *v;
    int64_t i;
    if (n < 0) gd_falhar("E3003", onde, "tamanho negativo para o vetor");
    v = gd_vetor_novo(n);
    for (i = 0; i < n; i++) v->d[i] = x;
    v->n = n;
    return v;
}

/* cópia funda: `prof` níveis de vetores dentro de vetores */
GD_APOIO gd_vetor *gd_vetor_clonar(gd_vetor *v, int prof) {
    gd_vetor *c = gd_vetor_novo(v->n);
    int64_t i;
    for (i = 0; i < v->n; i++) {
        c->d[i] = v->d[i];
        if (prof > 1) c->d[i].v = gd_vetor_clonar(v->d[i].v, prof - 1);
    }
    c->n = v->n;
    return c;
}

/* vetor(n, outroVetor): cada posição ganha a sua cópia */
GD_APOIO gd_vetor *gd_vetor_repetido_v(int64_t n, gd_vetor *modelo, int prof, const char *onde) {
    gd_vetor *v;
    int64_t i;
    if (n < 0) gd_falhar("E3003", onde, "tamanho negativo para o vetor");
    v = gd_vetor_novo(n);
    for (i = 0; i < n; i++) v->d[i].v = gd_vetor_clonar(modelo, prof);
    v->n = n;
    return v;
}

/* ----- métodos de texto ----- */

GD_APOIO gd_texto gd_texto_repetir(gd_texto t, int64_t n, const char *onde) {
    gd_buf b = {0};
    int64_t i;
    if (n < 0) gd_falhar("E3003", onde, "repetir um número negativo de vezes: %lld", (long long)n);
    if ((double)strlen(t) * (double)n > 100000000.0) gd_falhar("E3003", onde, "o texto repetido ficaria grande demais");
    gd_buf_txt(&b, "");
    for (i = 0; i < n; i++) gd_buf_txt(&b, t);
    return gd_buf_fim(&b);
}

/* maiúsculas e minúsculas: ASCII e as letras acentuadas do Latin-1 */
GD_APOIO gd_car gd_car_caixa(gd_car c, bool maiuscula) {
    if (maiuscula) {
        if (c >= 'a' && c <= 'z') return c - 32;
        if (c >= 0xE0 && c <= 0xFE && c != 0xF7) return c - 32;
    } else {
        if (c >= 'A' && c <= 'Z') return c + 32;
        if (c >= 0xC0 && c <= 0xDE && c != 0xD7) return c + 32;
    }
    return c;
}

GD_APOIO gd_texto gd_texto_caixa(gd_texto t, bool maiuscula) {
    gd_buf b = {0};
    const char *p = t;
    gd_buf_txt(&b, "");
    while (*p) gd_buf_car(&b, gd_car_caixa(gd_utf8_ler(&p), maiuscula));
    return gd_buf_fim(&b);
}

GD_APOIO bool gd_texto_comeca(gd_texto t, gd_texto p) {
    return strncmp(t, p, strlen(p)) == 0;
}

GD_APOIO bool gd_texto_termina(gd_texto t, gd_texto p) {
    size_t a = strlen(t), b = strlen(p);
    return b <= a && strcmp(t + a - b, p) == 0;
}

/* ----- entrada e saída ----- */

GD_APOIO void gd_escreva(int64_t n, const gd_texto *partes, gd_texto separador, gd_texto fim) {
    int64_t i;
    for (i = 0; i < n; i++) {
        if (i > 0) fputs(separador, stdout);
        fputs(partes[i], stdout);
    }
    fputs(fim, stdout);
}

GD_APOIO gd_texto gd_leia(gd_texto mensagem, const char *onde) {
    gd_buf b = {0};
    int c;
    bool leu = false;
    if (mensagem) fputs(mensagem, stdout);
    fflush(stdout);
    while ((c = getchar()) != EOF) {
        leu = true;
        if (c == '\n') break;
        {
            char ch = (char)c;
            gd_buf_bytes(&b, &ch, 1);
        }
    }
    if (!leu) {
        gd_falhar("E3030", onde, "a entrada acabou: o programa pediu um valor, mas não há mais nada para ler");
    }
    if (b.n > 0 && b.d[b.n - 1] == '\r') b.d[--b.n] = 0;
    return gd_buf_fim(&b);
}

GD_APOIO gd_texto gd_aparar(gd_texto t) {
    size_t n;
    char *c;
    while (*t == ' ' || *t == '\t' || *t == '\n' || *t == '\r' || *t == '\f' || *t == '\v') t++;
    n = strlen(t);
    while (n > 0 && strchr(" \t\n\r\f\v", t[n - 1])) n--;
    c = gd_memoria(n + 1);
    memcpy(c, t, n);
    c[n] = 0;
    return c;
}

GD_APOIO bool gd_texto_inteiro(gd_texto t, int64_t *saida) {
    gd_texto a = gd_aparar(t);
    char *s = gd_memoria(strlen(a) + 1), *fim;
    size_t n = 0;
    const char *p;
    for (p = a; *p; p++) {
        if (*p != '_') s[n++] = *p;
    }
    s[n] = 0;
    p = s;
    if (*p == '+') p++;
    if (*p == 0 || *p == ' ' || *p == '+') return false;
    errno = 0;
    *saida = strtoll(p, &fim, 10);
    return errno == 0 && *fim == 0;
}

GD_APOIO bool gd_texto_real(gd_texto t, double *saida) {
    char *s = (char *)gd_aparar(t), *fim, *v;
    const char *p;
    if (*s == 0) return false;
    if (strchr(s, ',') && !strchr(s, '.')) {
        while ((v = strchr(s, ',')) != NULL) *v = '.';
    }
    p = s;
    if (*p == '+') p++;
    for (v = (char *)p; *v; v++) {
        if (((*v >= 'a' && *v <= 'z') || (*v >= 'A' && *v <= 'Z')) && *v != 'e' && *v != 'E') return false;
    }
    if (*p == 0 || *p == ' ') return false;
    *saida = strtod(p, &fim);
    return *fim == 0;
}

GD_APOIO int64_t gd_leia_inteiro(gd_texto mensagem, const char *onde) {
    for (;;) {
        gd_texto l = gd_leia(mensagem, onde);
        int64_t n;
        if (gd_texto_inteiro(l, &n)) return n;
        printf("\"%s\" não é um número inteiro. Tente de novo.\n", gd_aparar(l));
    }
}

GD_APOIO double gd_leia_real(gd_texto mensagem, const char *onde) {
    for (;;) {
        gd_texto l = gd_leia(mensagem, onde);
        double x;
        if (gd_texto_real(l, &x)) return x;
        printf("\"%s\" não é um número. Tente de novo.\n", gd_aparar(l));
    }
}

GD_APOIO int64_t gd_inteiro_de_texto(gd_texto t, const char *onde) {
    int64_t n;
    if (!gd_texto_inteiro(t, &n)) gd_falhar("E3003", onde, "\"%s\" não é um número inteiro", t);
    return n;
}

GD_APOIO double gd_real_de_texto(gd_texto t, const char *onde) {
    double x;
    if (!gd_texto_real(t, &x)) gd_falhar("E3003", onde, "\"%s\" não é um número", t);
    return x;
}

/* ------------------------------------------------------------------------
 * Fim do apoio. Daqui para baixo, o programa.
 * ------------------------------------------------------------------------ */
