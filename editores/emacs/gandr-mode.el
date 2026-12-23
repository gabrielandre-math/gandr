;;; gandr-mode.el --- Modo para a linguagem Gandr -*- lexical-binding: t; -*-

;; Autor: gabrielandre-math
;; Versão: 0.1.0
;; Requer: (emacs "27.1")
;; Palavras-chave: languages, gandr
;; URL: https://github.com/gabrielandre-math/gandr
;; SPDX-License-Identifier: MPL-2.0

;;; Commentary:

;; Modo de edição para arquivos .gandr:
;;
;; - `gandr-mode': realce por expressões regulares, comentários `//' e
;;   `/* */' aninhados, textos, recuo por chaves e `caso ...:'.
;; - `gandr-ts-mode' (Emacs 29 ou mais novo, com a gramática tree-sitter do
;;   Gandr instalada): realce e recuo pela árvore sintática.
;; - Servidor de linguagem com o eglot (`gandr lsp'), registrado
;;   automaticamente quando o eglot carrega.
;; - Depurador com o dape (`gandr dap'), registrado quando o dape carrega.
;; - Comandos `gandr-executar' (C-c C-c), `gandr-passo-a-passo' (C-c C-p),
;;   `gandr-testar' (C-c C-t) e `gandr-explicar' (C-c C-e).
;;
;; Instalação: veja editores/emacs/LEIA-ME.md.

;;; Code:

(require 'compile)
(require 'comint)

(defgroup gandr nil
  "Suporte à linguagem Gandr."
  :group 'languages
  :prefix "gandr-")

(defcustom gandr-executavel "gandr"
  "Caminho do executável do Gandr."
  :type 'string)

(defcustom gandr-nivel ""
  "Nível para arquivos sem a diretiva #nível (vazio: o padrão do Gandr)."
  :type 'string)

(defcustom gandr-dicas t
  "Se o servidor de linguagem mostra as dicas D0xxx."
  :type 'boolean)

(defcustom gandr-recuo 4
  "Colunas de cada nível de recuo."
  :type 'integer
  :safe #'integerp)

;;;; Palavras

(defconst gandr--palavras-controle
  '("se" "senão" "senao" "enquanto" "fazer" "faça" "faca" "repita" "repetir"
    "até" "ate" "para" "cada" "passo" "escolha" "escolher" "caso" "padrão"
    "padrao" "sustar" "continua" "continuar" "retorna" "retornar" "tente"
    "tentar" "pegue" "pegar" "finalmente" "falhar" "tendo" "asserção"
    "assercao" "aguardar" "produzir" "tarefa" "paralelo" "contar" "operações" "operacoes"
    "então" "entao" "fimse" "fimpara" "fimenquanto" "fimescolha" "outrocaso")
  "Palavras de controle de fluxo.")

(defconst gandr--palavras-declaracao
  '("var" "variável" "variavel" "const" "constante" "fixo" "função" "funcao"
    "classe" "interface" "enumeração" "enumeracao" "registro" "extensão"
    "extensao" "mescla" "módulo" "modulo" "construtor" "operador" "obter"
    "definir" "tipo")
  "Palavras que declaram algo.")

(defconst gandr--palavras-modificador
  '("público" "publico" "privado" "protegido" "estático" "estatico"
    "abstrata" "abstrato" "final" "estrangeira" "herda" "implementa"
    "assíncrona" "assincrona" "substituir")
  "Modificadores.")

(defconst gandr--palavras-importacao
  '("importar" "exportar" "como" "tudo")
  "Palavras de importação.")

(defconst gandr--palavras-operador
  '("e" "ou" "não" "nao" "em" "contém" "contem" "é" "novo")
  "Operadores escritos com palavras.")

(defconst gandr--constantes
  '("verdadeiro" "falso" "nulo" "isto" "super")
  "Constantes e nomes especiais.")

(defconst gandr--tipos
  '("inteiro" "inteiroGrande" "longo" "real" "número" "numero" "decimal"
    "lógico" "logico" "caractere" "texto" "vetor" "dicionário" "dicionario"
    "conjunto" "intervalo" "qualquer" "vazio" "nunca" "tarefa"
    "int" "long" "short" "byte" "sbyte" "ushort" "uint" "float" "double")
  "Tipos da linguagem.")

(defconst gandr--funcoes
  '("escreva" "escrever" "leia" "ler" "ajuda" "tamanho" "clonar" "medir")
  "Funções da biblioteca mais usadas.")

(defun gandr--palavras (lista)
  "Expressão regular que casa uma das palavras de LISTA, inteira."
  (concat "\\_<" (regexp-opt lista t) "\\_>"))

(defconst gandr--nome "[[:alpha:]_][[:alnum:]_]*"
  "Um nome do Gandr.")

(defvar gandr-font-lock-keywords
  `(;; diretivas: #nível poo, #dicas desligar D0003
    ("^[ \t]*\\(#[ \t]*\\(?:nível\\|nivel\\|paradigma\\|dicas\\|formas\\)\\)\\_>[ \t]*\\([[:alnum:]_-]*\\)"
     (1 font-lock-preprocessor-face)
     (2 font-lock-constant-face))
    ;; decoradores: @teste, @visualizar(...)
    ("\\(@[[:alpha:]_][[:alnum:]_.]*\\)" 1 font-lock-preprocessor-face)
    ;; regex literal: r/.../i
    ("\\_<\\(r/\\(?:\\\\.\\|\\[\\(?:\\\\.\\|[^]\\\n]\\)*\\]\\|[^/\\\n[]\\)+/[[:alpha:]]*\\)"
     1 font-lock-string-face)
    ;; função nome, classe Nome, tipo Nome =
    (,(concat "\\_<\\(?:função\\|funcao\\)\\_>[ \t]+\\(" gandr--nome "\\)")
     1 font-lock-function-name-face)
    (,(concat "\\_<\\(?:classe\\|interface\\|enumeração\\|enumeracao\\|registro\\|mescla\\|módulo\\|modulo\\)\\_>"
              "\\(?:[ \t]+\\(?:abstrata\\|abstrato\\|estrangeira\\|final\\)\\)*[ \t]+\\(" gandr--nome "\\)")
     1 font-lock-type-face)
    (,(concat "\\_<tipo\\_>[ \t]+\\(" gandr--nome "\\)[^=\n]*=[^=]")
     1 font-lock-type-face)
    (,(concat "\\_<\\(?:var\\|variável\\|variavel\\|const\\|constante\\|fixo\\)\\_>[ \t]+\\(" gandr--nome "\\)")
     1 font-lock-variable-name-face)
    (,(gandr--palavras gandr--palavras-controle) . font-lock-keyword-face)
    (,(gandr--palavras gandr--palavras-declaracao) . font-lock-keyword-face)
    (,(gandr--palavras gandr--palavras-modificador) . font-lock-keyword-face)
    (,(gandr--palavras gandr--palavras-importacao) . font-lock-keyword-face)
    (,(gandr--palavras gandr--palavras-operador) . font-lock-keyword-face)
    (,(gandr--palavras gandr--constantes) . font-lock-constant-face)
    (,(gandr--palavras gandr--tipos) . font-lock-type-face)
    (,(concat (gandr--palavras gandr--funcoes) "[ \t]*[({]") 1 font-lock-builtin-face)
    ;; chamadas: nome(
    (,(concat "\\(" gandr--nome "\\)[ \t]*(") 1 font-lock-function-call-face)
    ;; nomes em maiúsculas: constantes
    ("\\_<[[:upper:]][[:upper:][:digit:]_]+\\_>" . font-lock-constant-face)
    ;; nomes com inicial maiúscula: tipos
    ("\\_<[[:upper:]][[:alnum:]_]*\\_>" . font-lock-type-face)
    ;; números (inclusive inteiros grandes: 123g)
    ("\\_<[0-9][0-9_]*\\(?:\\.[0-9][0-9_]*\\)?\\(?:[eE][+-]?[0-9]+\\)?g?\\_>" . font-lock-number-face))
  "Realce do `gandr-mode'.")

;; `font-lock-function-call-face' e `font-lock-number-face' são do Emacs 29.
(unless (facep 'font-lock-function-call-face)
  (defface font-lock-function-call-face '((t :inherit font-lock-function-name-face))
    "Chamadas de função (para Emacs anteriores ao 29)."))
(unless (facep 'font-lock-number-face)
  (defface font-lock-number-face '((t :inherit font-lock-constant-face))
    "Números (para Emacs anteriores ao 29)."))

;;;; Sintaxe

(defvar gandr-mode-syntax-table
  (let ((tabela (make-syntax-table)))
    ;; comentários // e /* */ (aninhados)
    (modify-syntax-entry ?/ ". 124" tabela)
    (modify-syntax-entry ?* ". 23bn" tabela)
    (modify-syntax-entry ?\n ">" tabela)
    ;; textos e caracteres
    (modify-syntax-entry ?\" "\"" tabela)
    (modify-syntax-entry ?' "\"" tabela)
    (modify-syntax-entry ?` "\"" tabela)
    (modify-syntax-entry ?\\ "\\" tabela)
    ;; nomes
    (modify-syntax-entry ?_ "_" tabela)
    ;; operadores
    (dolist (c '(?+ ?- ?= ?< ?> ?% ?& ?| ?^ ?! ?? ?~ ?#))
      (modify-syntax-entry c "." tabela))
    tabela)
  "Tabela de sintaxe do `gandr-mode'.")

;;;; Recuo

(defconst gandr--re-caso "\\_<\\(?:caso\\|padrão\\|padrao\\)\\_>"
  "Começo de um ramo de `escolha'.")

(defun gandr--dentro-de-caso-p (abre)
  "Se a linha atual fica dentro de um `caso ...:' do bloco aberto em ABRE."
  (save-excursion
    (let (achou parar)
      (while (and (not achou) (not parar))
        (if (or (/= (forward-line -1) 0) (<= (point) abre))
            (setq parar t)
          (back-to-indentation)
          (when (and (eq (nth 1 (syntax-ppss)) abre)
                     (looking-at-p gandr--re-caso))
            (setq achou t))))
      achou)))

(defun gandr--coluna ()
  "Coluna de recuo da linha atual, ou nil para deixar como está."
  (let* ((estado (save-excursion (syntax-ppss (line-beginning-position))))
         (abre (nth 1 estado)))
    (cond
     ;; dentro de um texto de três aspas ou de um comentário de bloco
     ((or (nth 3 estado) (nth 4 estado)) nil)
     ((null abre) 0)
     (t
      (let ((coluna (+ gandr-recuo
                       (save-excursion (goto-char abre) (current-indentation)))))
        (save-excursion
          (back-to-indentation)
          (cond
           ((looking-at-p "[]})]") (- coluna gandr-recuo))
           ((looking-at-p gandr--re-caso) coluna)
           ((gandr--dentro-de-caso-p abre) (+ coluna gandr-recuo))
           (t coluna))))))))

(defun gandr-indent-line ()
  "Recua a linha atual: um nível a mais que a linha do bloco aberto."
  (interactive)
  (let ((coluna (gandr--coluna)))
    (if (null coluna)
        'noindent
      (let ((deslocamento (- (current-column) (current-indentation))))
        (indent-line-to coluna)
        (when (> deslocamento 0)
          (forward-char deslocamento))))))

;;;; Comandos

(defun gandr--arquivo ()
  "O arquivo do buffer atual, salvo."
  (unless buffer-file-name
    (user-error "Salve o arquivo antes de executar"))
  (when (buffer-modified-p)
    (save-buffer))
  buffer-file-name)

(defun gandr--raiz ()
  "A raiz do projeto: a pasta com pacote.toml, ou a pasta do arquivo."
  (or (and buffer-file-name (locate-dominating-file buffer-file-name "pacote.toml"))
      default-directory))

(defun gandr-executar (&optional passo-a-passo)
  "Executa o arquivo atual com `gandr executar'.
O programa roda num buffer interativo, então `leia()' funciona. Com
PASSO-A-PASSO, usa `--passo-a-passo'."
  (interactive "P")
  (let* ((arquivo (gandr--arquivo))
         (default-directory (file-name-directory arquivo)))
    (compile (mapconcat #'shell-quote-argument
                        (append (list gandr-executavel "executar")
                                (when passo-a-passo (list "--passo-a-passo"))
                                (list arquivo))
                        " ")
             t)))

(defun gandr-passo-a-passo ()
  "Executa o arquivo atual passo a passo."
  (interactive)
  (gandr-executar t))

(defun gandr-testar (&optional so-o-arquivo)
  "Roda `gandr testar' na raiz do projeto.
Com SO-O-ARQUIVO (prefixo C-u), só os testes do arquivo atual."
  (interactive "P")
  (let ((default-directory (gandr--raiz)))
    (compile (mapconcat #'shell-quote-argument
                        (append (list gandr-executavel "testar")
                                (when so-o-arquivo (list (gandr--arquivo))))
                        " "))))

(defun gandr-explicar (codigo)
  "Mostra a explicação longa do erro CODIGO (`gandr explicar')."
  (interactive
   (list (read-string "Código do erro: "
                      (let ((d (car (and (fboundp 'flymake-diagnostics)
                                         (flymake-diagnostics (point))))))
                        (when (and d (string-match "[EWD][0-9]\\{4\\}" (flymake-diagnostic-text d)))
                          (match-string 0 (flymake-diagnostic-text d)))))))
  (let ((buffer (get-buffer-create "*gandr explicar*")))
    (with-current-buffer buffer
      (let ((inhibit-read-only t))
        (erase-buffer)
        (call-process gandr-executavel nil t nil "explicar" codigo)
        (goto-char (point-min)))
      (special-mode))
    (display-buffer buffer)))

;; Erros no formato do Gandr: " --> arquivo:linha:coluna"
(add-to-list 'compilation-error-regexp-alist-alist
             '(gandr "^ *--> \\(.+?\\):\\([0-9]+\\):\\([0-9]+\\)" 1 2 3))
(add-to-list 'compilation-error-regexp-alist 'gandr)

(defvar gandr-mode-map
  (let ((mapa (make-sparse-keymap)))
    (define-key mapa (kbd "C-c C-c") #'gandr-executar)
    (define-key mapa (kbd "C-c C-p") #'gandr-passo-a-passo)
    (define-key mapa (kbd "C-c C-t") #'gandr-testar)
    (define-key mapa (kbd "C-c C-e") #'gandr-explicar)
    mapa)
  "Atalhos do `gandr-mode' e do `gandr-ts-mode'.")

;;;; Modo

(defun gandr--configuracao-comum ()
  "Opções comuns ao `gandr-mode' e ao `gandr-ts-mode'."
  (setq-local comment-start "// ")
  (setq-local comment-end "")
  (setq-local comment-start-skip "\\(?://+\\|/\\*+\\)\\s *")
  (setq-local indent-tabs-mode nil)
  (setq-local tab-width gandr-recuo)
  (setq-local electric-indent-chars (append "{}()[]:" electric-indent-chars)))

;;;###autoload
(define-derived-mode gandr-mode prog-mode "Gandr"
  "Modo para editar programas Gandr.

\\{gandr-mode-map}"
  :syntax-table gandr-mode-syntax-table
  (gandr--configuracao-comum)
  (setq-local font-lock-defaults '(gandr-font-lock-keywords))
  (setq-local indent-line-function #'gandr-indent-line))

;;;; Tree-sitter (Emacs 29 ou mais novo)

(declare-function treesit-parser-create "treesit.c")
(declare-function treesit-ready-p "treesit.el")
(declare-function treesit-font-lock-rules "treesit.el")
(declare-function treesit-major-mode-setup "treesit.el")
(defvar treesit-language-source-alist)
(defvar treesit-font-lock-settings)
(defvar treesit-font-lock-feature-list)
(defvar treesit-simple-indent-rules)
(defvar treesit-defun-type-regexp)

(defun gandr--regras-realce ()
  "Regras de realce do `gandr-ts-mode'."
  (treesit-font-lock-rules
   :language 'gandr
   :feature 'comment
   '((comentario) @font-lock-comment-face)

   :language 'gandr
   :feature 'string
   '((texto) @font-lock-string-face
     (texto_multilinha) @font-lock-string-face
     (caractere) @font-lock-string-face
     (regex) @font-lock-string-face)

   :language 'gandr
   :feature 'escape
   :override t
   '((sequencia_escape) @font-lock-escape-face
     (interpolacao "${" @font-lock-misc-punctuation-face
                   "}" @font-lock-misc-punctuation-face))

   :language 'gandr
   :feature 'keyword
   '((diretiva) @font-lock-preprocessor-face
     (decorador) @font-lock-preprocessor-face
     ["função" "retorna" "se" "senão" "enquanto" "para" "cada" "em"
      "escolha" "caso" "padrão" "classe" "interface" "registro"
      "importar" "exportar" "var" "const" "novo" "e" "ou" "não"]
     @font-lock-keyword-face)

   :language 'gandr
   :feature 'constant
   '((verdadeiro) @font-lock-constant-face
     (falso) @font-lock-constant-face
     (nulo) @font-lock-constant-face)

   :language 'gandr
   :feature 'number
   '((inteiro) @font-lock-number-face
     (real) @font-lock-number-face)

   :language 'gandr
   :feature 'definition
   '((declaracao_funcao nome: (identificador) @font-lock-function-name-face)
     (metodo nome: (identificador) @font-lock-function-name-face)
     (declaracao_classe nome: (identificador) @font-lock-type-face)
     (declaracao_interface nome: (identificador) @font-lock-type-face)
     (declaracao_registro nome: (identificador) @font-lock-type-face)
     (declaracao_enumeracao nome: (identificador) @font-lock-type-face)
     (parametro nome: (identificador) @font-lock-variable-name-face))

   :language 'gandr
   :feature 'function
   '((chamada funcao: (identificador) @font-lock-function-call-face)
     (chamada funcao: (acesso_membro propriedade: (identificador)
                                     @font-lock-function-call-face)))

   :language 'gandr
   :feature 'type
   '((tipo_simples) @font-lock-type-face)

   :language 'gandr
   :feature 'property
   '((acesso_membro propriedade: (identificador) @font-lock-property-use-face))))

(defvar gandr--regras-recuo
  '((gandr
     ((parent-is "programa") column-0 0)
     ((node-is "}") parent-bol 0)
     ((node-is "]") parent-bol 0)
     ((node-is ")") parent-bol 0)
     ;; blocos no estilo do VisuAlg: `faça ... fimpara', `então ... fimse'
     ((node-is "fimpara") parent-bol 0)
     ((node-is "fimenquanto") parent-bol 0)
     ((node-is "fimse") parent-bol 0)
     ((node-is "fimescolha") parent-bol 0)
     ((node-is "clausula_senao") parent-bol 0)
     ((node-is "até") parent-bol 0)
     ((parent-is "bloco_palavras") grand-parent gandr-recuo)
     ((node-is "caso") parent-bol gandr-recuo)
     ((node-is "caso_padrao") parent-bol gandr-recuo)
     ((parent-is "caso") parent-bol gandr-recuo)
     ((parent-is "caso_padrao") parent-bol gandr-recuo)
     ((parent-is "comentario") prev-adaptive-prefix 0)
     ((parent-is "texto_multilinha") no-indent 0)
     (no-node parent-bol gandr-recuo)
     (catch-all parent-bol gandr-recuo)))
  "Regras de recuo do `gandr-ts-mode'.")

;;;###autoload
(define-derived-mode gandr-ts-mode prog-mode "Gandr[ts]"
  "Modo para editar programas Gandr com tree-sitter.

Precisa da gramática tree-sitter do Gandr: veja `gandr-instalar-gramatica'.

\\{gandr-mode-map}"
  :syntax-table gandr-mode-syntax-table
  (gandr--configuracao-comum)
  (when (treesit-ready-p 'gandr)
    (treesit-parser-create 'gandr)
    (setq-local treesit-font-lock-settings (gandr--regras-realce))
    (setq-local treesit-font-lock-feature-list
                '((comment definition)
                  (keyword string type)
                  (constant number escape function)
                  (property)))
    (setq-local treesit-simple-indent-rules gandr--regras-recuo)
    (setq-local treesit-defun-type-regexp
                (regexp-opt '("declaracao_funcao" "metodo" "declaracao_classe")))
    (treesit-major-mode-setup)))

(defun gandr-instalar-gramatica ()
  "Baixa e compila a gramática tree-sitter do Gandr (Emacs 29 ou mais novo)."
  (interactive)
  (unless (fboundp 'treesit-install-language-grammar)
    (user-error "Este Emacs não tem tree-sitter (precisa do Emacs 29 compilado com ele)"))
  (add-to-list 'treesit-language-source-alist
               '(gandr "https://github.com/gabrielandre-math/gandr" "main"
                       "editores/tree-sitter-gandr/src"))
  (treesit-install-language-grammar 'gandr))

;;;; Servidor de linguagem (eglot) e depurador (dape)

(defun gandr--opcoes-iniciais ()
  "Opções de inicialização do servidor de linguagem."
  (list :nivel gandr-nivel :dicas (list :ativas (if gandr-dicas t :json-false))))

(defun gandr--contato-eglot (&rest _)
  "Comando do servidor de linguagem para o eglot."
  (list gandr-executavel "lsp" :initializationOptions (gandr--opcoes-iniciais)))

(with-eval-after-load 'eglot
  (defvar eglot-server-programs)
  (add-to-list 'eglot-server-programs
               '((gandr-mode gandr-ts-mode) . gandr--contato-eglot)))

(with-eval-after-load 'dape
  (defvar dape-configs)
  (add-to-list 'dape-configs
               `(gandr
                 modes (gandr-mode gandr-ts-mode)
                 command ,gandr-executavel
                 command-args ("dap")
                 :type "gandr"
                 :request "launch"
                 :program dape-buffer-default
                 :cwd dape-cwd-fn
                 :entrada ""
                 :stopOnEntry nil)))

;;;###autoload
(add-to-list 'auto-mode-alist '("\\.gandr\\'" . gandr-mode))

(provide 'gandr-mode)

;;; gandr-mode.el ends here
