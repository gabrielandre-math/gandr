# Gandr no Emacs

`gandr-mode.el` traz:

| Recurso | Como |
|---|---|
| `gandr-mode` | realce por expressões regulares, comentários `//` e `/* */` aninhados, textos, recuo por blocos e por `caso ...:` |
| `gandr-ts-mode` | realce e recuo pela gramática tree-sitter do Gandr (Emacs 29 ou mais novo) |
| Servidor de linguagem | `gandr lsp` pelo eglot (vem com o Emacs 29), registrado sozinho quando o eglot carrega |
| Depurador | `gandr dap` pelo [dape](https://github.com/svaante/dape), registrado sozinho quando o dape carrega |
| `C-c C-c` | `gandr-executar`: roda o arquivo num buffer interativo (`leia()` funciona); com `C-u`, passo a passo |
| `C-c C-p` | `gandr-passo-a-passo` |
| `C-c C-t` | `gandr-testar`: `gandr testar` na raiz do projeto (a pasta com `pacote.toml`); com `C-u`, só o arquivo atual |
| `C-c C-e` | `gandr-explicar`: a explicação longa de um código de erro, sugerindo o do diagnóstico sob o cursor |

Os erros no formato do Gandr (` --> arquivo:linha:coluna`) ficam clicáveis
nos buffers de compilação.

## Instalar

Com o `use-package` (Emacs 29 ou mais novo), apontando para um clone do
repositório:

```elisp
(use-package gandr-mode
  :load-path "~/gandr/editores/emacs"
  :mode ("\\.gandr\\'" . gandr-mode)
  :hook (gandr-mode . eglot-ensure)
  :custom
  (gandr-executavel "gandr")
  (gandr-nivel ""))
```

Sem o `use-package`:

```elisp
(add-to-list 'load-path "~/gandr/editores/emacs")
(require 'gandr-mode)
(add-hook 'gandr-mode-hook #'eglot-ensure)
```

### Tree-sitter

No Emacs 29 ou mais novo compilado com tree-sitter, `M-x gandr-instalar-gramatica`
baixa e compila a gramática de `editores/tree-sitter-gandr`. Depois, para usar o
modo tree-sitter nos arquivos `.gandr`:

```elisp
(add-to-list 'major-mode-remap-alist '(gandr-mode . gandr-ts-mode))
```

### Depurador

Com o dape instalado, `M-x dape` e escolha `gandr`. Para passar a entrada do
programa (as linhas que `leia()` lê), escreva na linha do dape, por exemplo:
`gandr :entrada "5\n7"`; ou `gandr :arquivoEntrada "entrada.txt"`.

## Opções

`M-x customize-group RET gandr`: `gandr-executavel`, `gandr-nivel` (nível para
arquivos sem `#nivel`), `gandr-dicas` (dicas D0xxx do servidor de linguagem) e
`gandr-recuo` (colunas por nível, 4).

## Publicar (não feito)

O caminho usual é o MELPA: um pull request ao `melpa/melpa` com a receita
`recipes/gandr-mode`:

```elisp
(gandr-mode :fetcher github
            :repo "gabrielandre-math/gandr"
            :files ("editores/emacs/gandr-mode.el"))
```

Antes, o projeto precisa de uma licença (o MELPA exige uma licença livre no
cabeçalho do arquivo) e o arquivo deve passar no `package-lint` e no
`checkdoc`. Nada disso foi enviado.
