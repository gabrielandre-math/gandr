/*
 * Analisador externo da gramática do Gandr.
 *
 * Cuida do que uma gramática livre de contexto não expressa bem:
 *
 *   - o fim automático de instrução na quebra de linha. Ele só é produzido
 *     quando a gramática aceita um fim de instrução naquele ponto; assim, uma
 *     linha que termina em operador, vírgula ou parêntese aberto continua na
 *     seguinte. Uma linha que começa com `.` ou `?.` continua a anterior
 *     (cadeias fluentes). Antes de `}` e no fim do arquivo o fim é implícito;
 *   - comentários de linha e de bloco, com blocos aninhados (um bloco
 *     aberto dentro de outro precisa ser fechado antes do de fora);
 *   - o conteúdo dos textos entre aspas, que para em `\`, nas aspas de
 *     fechamento e em `${` (início de interpolação);
 *   - textos de várias linhas com três aspas.
 */

#include "tree_sitter/parser.h"
#include <string.h>

#include <stdbool.h>
#include <stdint.h>

enum TokenType {
  FIM_AUTOMATICO,
  COMENTARIO,
  CONTEUDO_TEXTO_DUPLO,
  CONTEUDO_TEXTO_SIMPLES,
  TEXTO_MULTILINHA,
  SENTINELA_ERRO,
};

void *tree_sitter_gandr_external_scanner_create(void) { return NULL; }

void tree_sitter_gandr_external_scanner_destroy(void *payload) { (void)payload; }

unsigned tree_sitter_gandr_external_scanner_serialize(void *payload, char *buffer) {
  (void)payload;
  (void)buffer;
  return 0;
}

void tree_sitter_gandr_external_scanner_deserialize(void *payload, const char *buffer,
                                                    unsigned length) {
  (void)payload;
  (void)buffer;
  (void)length;
}

static inline void avancar(TSLexer *lexer) { lexer->advance(lexer, false); }

static inline void pular(TSLexer *lexer) { lexer->advance(lexer, true); }

static inline bool espaco_horizontal(int32_t c) {
  return c == ' ' || c == '\t' || c == '\r' || c == '\f' || c == 0xFEFF;
}

static inline bool espaco(int32_t c) { return espaco_horizontal(c) || c == '\n'; }

/* Conteúdo de um texto entre aspas, até a aspa de fechamento, uma barra
 * invertida, uma quebra de linha ou o início de uma interpolação `${`. */
static bool conteudo_texto(TSLexer *lexer, int32_t aspa, enum TokenType tipo) {
  bool tem = false;
  for (;;) {
    int32_t c = lexer->lookahead;
    if (c == 0 || c == aspa || c == '\\' || c == '\n') break;
    if (lexer->eof(lexer)) break;
    if (c == '$') {
      lexer->mark_end(lexer);
      avancar(lexer);
      if (lexer->lookahead == '{') {
        if (!tem) return false;
        lexer->result_symbol = tipo;
        return true;
      }
      tem = true;
      continue;
    }
    avancar(lexer);
    tem = true;
  }
  if (!tem) return false;
  lexer->mark_end(lexer);
  lexer->result_symbol = tipo;
  return true;
}

/* Comentário de linha ou de bloco aninhável. O cursor está na primeira `/`. */
static bool comentario(TSLexer *lexer) {
  avancar(lexer);
  if (lexer->lookahead == '/') {
    while (lexer->lookahead != '\n' && !lexer->eof(lexer)) avancar(lexer);
    lexer->mark_end(lexer);
    lexer->result_symbol = COMENTARIO;
    return true;
  }
  if (lexer->lookahead != '*') return false;
  avancar(lexer);
  unsigned nivel = 1;
  while (nivel > 0 && !lexer->eof(lexer)) {
    int32_t c = lexer->lookahead;
    avancar(lexer);
    if (c == '*' && lexer->lookahead == '/') {
      avancar(lexer);
      nivel--;
    } else if (c == '/' && lexer->lookahead == '*') {
      avancar(lexer);
      nivel++;
    }
  }
  lexer->mark_end(lexer);
  lexer->result_symbol = COMENTARIO;
  return true;
}

/* Texto de várias linhas: """...""" ou '''...'''. O cursor está na primeira aspa. */
static bool texto_multilinha(TSLexer *lexer) {
  int32_t aspa = lexer->lookahead;
  for (int i = 0; i < 3; i++) {
    if (lexer->lookahead != aspa) return false;
    avancar(lexer);
  }
  unsigned seguidas = 0;
  while (!lexer->eof(lexer)) {
    int32_t c = lexer->lookahead;
    avancar(lexer);
    if (c == '\\') {
      if (!lexer->eof(lexer)) avancar(lexer);
      seguidas = 0;
    } else if (c == aspa) {
      if (++seguidas == 3) {
        lexer->mark_end(lexer);
        lexer->result_symbol = TEXTO_MULTILINHA;
        return true;
      }
    } else {
      seguidas = 0;
    }
  }
  /* Texto não fechado: vai até o fim do arquivo. */
  lexer->mark_end(lexer);
  lexer->result_symbol = TEXTO_MULTILINHA;
  return true;
}

/* Depois de uma quebra de linha, decide se a próxima linha continua a
 * instrução atual: só quando começa com `.` (sem ser `..`) ou com `?.`. */
// A palavra adiante é `fimpara`, `fimenquanto`, `fimse` ou `fimescolha`
// (o fim do token já foi marcado antes, então o que ela lê não é consumido).
static bool comeca_fecho_de_palavra(TSLexer *lexer) {
  static const char *const FECHOS[] = {"fimpara", "fimenquanto", "fimse", "fimescolha"};
  char palavra[16];
  int n = 0;
  while (n < 15 && ((lexer->lookahead >= 'a' && lexer->lookahead <= 'z') ||
                    (lexer->lookahead >= 'A' && lexer->lookahead <= 'Z') ||
                    (lexer->lookahead >= '0' && lexer->lookahead <= '9') ||
                    lexer->lookahead == '_')) {
    palavra[n++] = (char)lexer->lookahead;
    avancar(lexer);
  }
  if (n == 15 || lexer->lookahead >= 0x80) return false;
  palavra[n] = '\0';
  for (unsigned i = 0; i < sizeof(FECHOS) / sizeof(FECHOS[0]); i++) {
    if (strcmp(palavra, FECHOS[i]) == 0) return true;
  }
  return false;
}

static bool proxima_linha_continua(TSLexer *lexer) {
  while (espaco(lexer->lookahead)) avancar(lexer);
  if (lexer->lookahead == '.') {
    avancar(lexer);
    return lexer->lookahead != '.';
  }
  if (lexer->lookahead == '?') {
    avancar(lexer);
    return lexer->lookahead == '.';
  }
  return false;
}

bool tree_sitter_gandr_external_scanner_scan(void *payload, TSLexer *lexer,
                                             const bool *validos) {
  (void)payload;

  bool recuperando = validos[SENTINELA_ERRO];

  if (!recuperando) {
    if (validos[CONTEUDO_TEXTO_DUPLO]) {
      return conteudo_texto(lexer, '"', CONTEUDO_TEXTO_DUPLO);
    }
    if (validos[CONTEUDO_TEXTO_SIMPLES]) {
      return conteudo_texto(lexer, '\'', CONTEUDO_TEXTO_SIMPLES);
    }
  }

  bool fim_valido = validos[FIM_AUTOMATICO] && !recuperando;

  while (espaco_horizontal(lexer->lookahead) || (!fim_valido && lexer->lookahead == '\n')) {
    pular(lexer);
  }

  if (fim_valido) {
    if (lexer->lookahead == '\n') {
      lexer->mark_end(lexer);
      avancar(lexer);
      if (proxima_linha_continua(lexer)) return false;
      lexer->result_symbol = FIM_AUTOMATICO;
      return true;
    }
    if (lexer->lookahead == '}' || lexer->eof(lexer)) {
      lexer->mark_end(lexer);
      lexer->result_symbol = FIM_AUTOMATICO;
      return true;
    }
    // `fimpara`, `fimenquanto`, `fimse` e `fimescolha` também terminam a
    // instrução, como a `}`: `para x em v faça escreva(x) fimpara`
    if (lexer->lookahead == 'f') {
      lexer->mark_end(lexer);
      if (comeca_fecho_de_palavra(lexer)) {
        lexer->result_symbol = FIM_AUTOMATICO;
        return true;
      }
      return false;
    }
  }

  if (lexer->lookahead == '/' && validos[COMENTARIO]) {
    return comentario(lexer);
  }

  if ((lexer->lookahead == '"' || lexer->lookahead == '\'') && validos[TEXTO_MULTILINHA] &&
      !recuperando) {
    return texto_multilinha(lexer);
  }

  return false;
}
