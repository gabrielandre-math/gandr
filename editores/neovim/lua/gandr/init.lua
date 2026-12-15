-- Plugin do Gandr para o Neovim: servidor de linguagem (`gandr lsp`),
-- depurador (`gandr dap`, pelo nvim-dap), analisador tree-sitter e os
-- comandos :GandrExecutar, :GandrTestar, :GandrPassoAPasso e :GandrExplicar.
--
-- Uso mínimo:
--   require('gandr').setup()
--
-- Todas as opções, com os valores padrão:
--   require('gandr').setup({
--     executavel = 'gandr',          -- caminho do executável
--     nivel = '',                    -- nível para arquivos sem a diretiva #nível
--     dicas = true,                  -- dicas D0xxx do servidor de linguagem
--     lsp = true,                    -- liga o servidor de linguagem
--     dap = true,                    -- registra o adaptador no nvim-dap, se instalado
--     treesitter = {                 -- registra o analisador no nvim-treesitter
--       url = 'https://github.com/gabrielandre-math/gandr',
--       location = 'editores/tree-sitter-gandr',
--       branch = 'main',
--     },
--     salvar_antes = true,           -- salva o arquivo antes de executar ou testar
--     terminal = { altura = 12 },    -- janela do terminal dos comandos
--   })

local M = {}

local TIPOS = { 'gandr', 'visualg', 'portugol', 'delegua' }

local padrao = {
  executavel = 'gandr',
  nivel = '',
  dicas = true,
  lsp = true,
  dap = true,
  treesitter = {
    url = 'https://github.com/gabrielandre-math/gandr',
    location = 'editores/tree-sitter-gandr',
    branch = 'main',
  },
  salvar_antes = true,
  terminal = { altura = 12 },
}

M.opcoes = vim.deepcopy(padrao)

local function avisar(msg, nivel)
  vim.notify('gandr: ' .. msg, nivel or vim.log.levels.WARN)
end

local function tem_executavel()
  if vim.fn.executable(M.opcoes.executavel) == 1 then
    return true
  end
  avisar(
    'não encontrei o executável `' .. M.opcoes.executavel .. '`. Instale o Gandr ou ajuste a opção `executavel`.',
    vim.log.levels.ERROR
  )
  return false
end

-- Servidor de linguagem ------------------------------------------------------

local function opcoes_iniciais()
  return { nivel = M.opcoes.nivel, dicas = { ativas = M.opcoes.dicas } }
end

local function raiz(arquivo)
  return vim.fs.root(arquivo, { 'pacote.toml', '.git' }) or vim.fs.dirname(arquivo)
end

local function configurar_lsp()
  local cmd = { M.opcoes.executavel, 'lsp' }

  -- Neovim 0.11 ou mais novo: configuração nativa, sem plugins.
  if vim.lsp.config and vim.lsp.enable then
    vim.lsp.config('gandr', {
      cmd = cmd,
      filetypes = TIPOS,
      root_markers = { 'pacote.toml', '.git' },
      init_options = opcoes_iniciais(),
      settings = { gandr = opcoes_iniciais() },
    })
    vim.lsp.enable('gandr')
    return
  end

  -- Versões anteriores com o nvim-lspconfig.
  local ok_configs, configs = pcall(require, 'lspconfig.configs')
  local ok_lspconfig, lspconfig = pcall(require, 'lspconfig')
  if ok_configs and ok_lspconfig then
    if not configs.gandr then
      configs.gandr = {
        default_config = {
          cmd = cmd,
          filetypes = TIPOS,
          root_dir = lspconfig.util.root_pattern('pacote.toml', '.git'),
          init_options = opcoes_iniciais(),
          settings = { gandr = opcoes_iniciais() },
          single_file_support = true,
        },
        docs = { description = 'Servidor de linguagem do Gandr (`gandr lsp`).' },
      }
    end
    lspconfig.gandr.setup({})
    return
  end

  -- Sem nenhum dos dois: vim.lsp.start a cada arquivo aberto.
  vim.api.nvim_create_autocmd('FileType', {
    group = vim.api.nvim_create_augroup('gandr_lsp', { clear = true }),
    pattern = TIPOS,
    callback = function(ev)
      vim.lsp.start({
        name = 'gandr',
        cmd = cmd,
        root_dir = raiz(vim.api.nvim_buf_get_name(ev.buf)),
        init_options = opcoes_iniciais(),
      })
    end,
  })
end

-- Depurador -------------------------------------------------------------------

-- Lê a entrada do programa (as linhas que `leia()` vai ler). `\n` separa linhas.
local function pedir_entrada()
  local texto = vim.fn.input('Entrada do programa (\\n separa as linhas): ')
  return (texto:gsub('\\n', '\n'))
end

local function configurar_dap()
  local ok, dap = pcall(require, 'dap')
  if not ok then
    return
  end
  dap.adapters.gandr = {
    type = 'executable',
    command = M.opcoes.executavel,
    args = { 'dap' },
  }
  local configuracoes = {
    {
      type = 'gandr',
      request = 'launch',
      name = 'Gandr: depurar arquivo atual',
      program = '${file}',
      cwd = '${workspaceFolder}',
      stopOnEntry = false,
    },
    {
      type = 'gandr',
      request = 'launch',
      name = 'Gandr: depurar com entrada',
      program = '${file}',
      cwd = '${workspaceFolder}',
      entrada = pedir_entrada,
      stopOnEntry = false,
    },
    {
      type = 'gandr',
      request = 'launch',
      name = 'Gandr: parar na primeira linha',
      program = '${file}',
      cwd = '${workspaceFolder}',
      stopOnEntry = true,
    },
  }
  for _, tipo in ipairs(TIPOS) do
    dap.configurations[tipo] = dap.configurations[tipo] or configuracoes
  end
end

-- Tree-sitter -----------------------------------------------------------------

local function configurar_treesitter()
  local ts = M.opcoes.treesitter
  if not ts then
    return
  end
  vim.treesitter.language.register('gandr', 'gandr')

  local ok, parsers = pcall(require, 'nvim-treesitter.parsers')
  if not ok then
    return
  end
  local info = {
    url = ts.url,
    location = ts.location,
    branch = ts.branch,
    revision = ts.revision,
    files = { 'src/parser.c', 'src/scanner.c' },
  }
  if parsers.get_parser_configs then
    -- nvim-treesitter, ramo master.
    parsers.get_parser_configs().gandr = { install_info = info, filetype = 'gandr' }
  else
    -- nvim-treesitter, ramo main: o registro precisa ser refeito a cada
    -- :TSUpdate. As consultas vêm da pasta queries/ deste plugin.
    local function registrar()
      require('nvim-treesitter.parsers').gandr = { install_info = info }
    end
    registrar()
    vim.api.nvim_create_autocmd('User', {
      group = vim.api.nvim_create_augroup('gandr_treesitter', { clear = true }),
      pattern = 'TSUpdate',
      callback = registrar,
    })
  end
end

-- Recuo pelo tree-sitter (usado em ftplugin/gandr.lua).
function M.recuo()
  local ok, nts = pcall(require, 'nvim-treesitter')
  if ok and type(nts.indentexpr) == 'function' then
    return nts.indentexpr()
  end
  local ok_ind, ind = pcall(require, 'nvim-treesitter.indent')
  if ok_ind and type(ind.get_indent) == 'function' then
    return ind.get_indent(vim.v.lnum)
  end
  return -1
end

-- Comandos --------------------------------------------------------------------

local function arquivo_atual(arg)
  if arg and arg ~= '' then
    return vim.fn.fnamemodify(arg, ':p')
  end
  local nome = vim.api.nvim_buf_get_name(0)
  if nome == '' then
    avisar('salve o arquivo antes de executar.')
    return nil
  end
  if M.opcoes.salvar_antes and vim.bo.modified then
    vim.cmd('silent write')
  end
  return nome
end

-- Abre um terminal numa janela embaixo e roda o comando nele. O terminal
-- aceita digitação, então `leia()` funciona como no terminal comum.
local function no_terminal(cmd, pasta)
  vim.cmd('botright ' .. M.opcoes.terminal.altura .. 'split')
  vim.cmd('enew')
  local opcoes = { cwd = pasta }
  if vim.fn.has('nvim-0.11') == 1 then
    opcoes.term = true
    vim.fn.jobstart(cmd, opcoes)
  else
    vim.fn.termopen(cmd, opcoes)
  end
  vim.bo.bufhidden = 'wipe'
  vim.cmd('startinsert')
end

function M.executar(arg, passo_a_passo)
  if not tem_executavel() then
    return
  end
  local arquivo = arquivo_atual(arg)
  if not arquivo then
    return
  end
  local cmd = { M.opcoes.executavel, 'executar' }
  if passo_a_passo then
    table.insert(cmd, '--passo-a-passo')
  end
  table.insert(cmd, arquivo)
  no_terminal(cmd, vim.fs.dirname(arquivo))
end

function M.testar(arg)
  if not tem_executavel() then
    return
  end
  if M.opcoes.salvar_antes then
    vim.cmd('silent! wall')
  end
  local cmd = { M.opcoes.executavel, 'testar' }
  local pasta
  if arg and arg ~= '' then
    local caminho = vim.fn.fnamemodify(arg, ':p')
    table.insert(cmd, caminho)
    pasta = vim.fn.isdirectory(caminho) == 1 and caminho or vim.fs.dirname(caminho)
  else
    local nome = vim.api.nvim_buf_get_name(0)
    pasta = nome ~= '' and raiz(nome) or vim.fn.getcwd()
  end
  no_terminal(cmd, pasta)
end

-- Mostra a explicação longa de um código de erro numa janela flutuante.
function M.explicar(codigo)
  if not tem_executavel() then
    return
  end
  if not codigo or codigo == '' then
    -- sem argumento: o código do diagnóstico na linha do cursor
    local linha = vim.api.nvim_win_get_cursor(0)[1] - 1
    for _, d in ipairs(vim.diagnostic.get(0, { lnum = linha })) do
      if d.code then
        codigo = tostring(d.code)
        break
      end
    end
  end
  if not codigo or codigo == '' then
    avisar('diga o código, por exemplo :GandrExplicar E0002, ou ponha o cursor numa linha com erro.')
    return
  end
  local saida = vim.fn.systemlist({ M.opcoes.executavel, 'explicar', codigo })
  local buf = vim.api.nvim_create_buf(false, true)
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, saida)
  vim.bo[buf].filetype = 'markdown'
  vim.bo[buf].bufhidden = 'wipe'
  local largura = math.min(90, math.floor(vim.o.columns * 0.8))
  local altura = math.min(#saida + 1, math.floor(vim.o.lines * 0.7))
  vim.api.nvim_open_win(buf, true, {
    relative = 'editor',
    width = largura,
    height = math.max(altura, 3),
    row = math.floor((vim.o.lines - altura) / 2),
    col = math.floor((vim.o.columns - largura) / 2),
    style = 'minimal',
    border = 'rounded',
    title = ' ' .. codigo .. ' ',
  })
  vim.keymap.set('n', 'q', '<cmd>close<cr>', { buffer = buf, nowait = true })
end

function M.criar_comandos()
  local cmd = vim.api.nvim_create_user_command
  cmd('GandrExecutar', function(a)
    M.executar(a.args, false)
  end, { nargs = '?', complete = 'file', desc = 'Executa o programa Gandr (o arquivo atual ou o dado)' })
  cmd('GandrPassoAPasso', function(a)
    M.executar(a.args, true)
  end, { nargs = '?', complete = 'file', desc = 'Executa o programa Gandr passo a passo' })
  cmd('GandrTestar', function(a)
    M.testar(a.args)
  end, { nargs = '?', complete = 'file', desc = 'Roda os testes (gandr testar) do projeto ou do caminho dado' })
  cmd('GandrExplicar', function(a)
    M.explicar(a.args)
  end, { nargs = '?', desc = 'Explica um código de erro do Gandr' })
end

-- Configuração ----------------------------------------------------------------

function M.setup(opcoes)
  M.opcoes = vim.tbl_deep_extend('force', vim.deepcopy(padrao), opcoes or {})
  if opcoes and opcoes.treesitter == false then
    M.opcoes.treesitter = false
  end
  if M.opcoes.lsp then
    configurar_lsp()
  end
  if M.opcoes.dap then
    configurar_dap()
  end
  configurar_treesitter()
end

return M
