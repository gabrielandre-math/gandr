-- Opções locais para arquivos .gandr.
vim.bo.commentstring = '// %s'
vim.bo.comments = 's1:/*,mb:*,ex:*/,://'
vim.bo.expandtab = true
vim.bo.shiftwidth = 4
vim.bo.softtabstop = 4
vim.bo.tabstop = 4

-- Realce e recuo pelo tree-sitter, quando o analisador estiver instalado.
if pcall(vim.treesitter.start) then
  vim.bo.indentexpr = "v:lua.require'gandr'.recuo()"
end

vim.b.undo_ftplugin = (vim.b.undo_ftplugin or '')
  .. '|setlocal commentstring< comments< expandtab< shiftwidth< softtabstop< tabstop< indentexpr<'
