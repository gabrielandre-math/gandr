-- Os comandos ficam disponíveis mesmo sem chamar require('gandr').setup();
-- o servidor de linguagem, o depurador e o tree-sitter dependem do setup.
if vim.g.loaded_gandr then
  return
end
vim.g.loaded_gandr = true

require('gandr').criar_comandos()
