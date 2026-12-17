package gandr.intellij;

import com.intellij.execution.configurations.GeneralCommandLine;
import com.intellij.lexer.Lexer;
import com.intellij.openapi.fileTypes.FileType;
import com.intellij.openapi.fileTypes.SyntaxHighlighter;
import com.intellij.openapi.fileTypes.SyntaxHighlighterFactory;
import com.intellij.psi.PsiFile;
import com.intellij.psi.tree.IElementType;
import com.intellij.testFramework.fixtures.BasePlatformTestCase;
import com.redhat.devtools.lsp4ij.LanguageServersRegistry;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import org.jetbrains.plugins.textmate.TextMateService;
import org.jetbrains.plugins.textmate.api.TextMateBundleProvider;

/**
 * O plugin carregado numa IDE sem tela: pacote TextMate, realce, ícone,
 * servidor de linguagem registrado no LSP4IJ e comandos de execução.
 */
public class GandrPluginTest extends BasePlatformTestCase {
    private static final List<String> ARQUIVOS = List.of(
            "package.json",
            "language-configuration.json",
            "language-configuration-visualg.json",
            "language-configuration-chaves.json",
            "syntaxes/gandr.tmLanguage.json",
            "syntaxes/visualg.tmLanguage.json",
            "syntaxes/portugol.tmLanguage.json",
            "syntaxes/delegua.tmLanguage.json");

    public void testPacoteTextMateCompleto() {
        List<TextMateBundleProvider.PluginBundle> pacotes = new GandrPacoteTextMate().getBundles();
        assertEquals(1, pacotes.size());
        Path pasta = pacotes.get(0).getPath();
        for (String nome : ARQUIVOS) {
            assertTrue("falta " + nome + " no pacote", Files.isRegularFile(pasta.resolve(nome)));
        }
    }

    public void testGramaticasReconhecidasPeloTextMate() {
        TextMateService.getInstance().reloadEnabledBundles();
        for (String arquivo : List.of("ola.gandr", "ola.alg", "ola.por", "ola.delegua")) {
            assertNotNull("o TextMate não reconhece " + arquivo,
                    TextMateService.getInstance().getLanguageDescriptorByFileName(arquivo));
        }
    }

    public void testRealceDasPalavrasChave() {
        TextMateService.getInstance().reloadEnabledBundles();
        PsiFile arquivo = myFixture.configureByText("ola.gandr",
                "função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n");
        FileType tipo = arquivo.getFileType();
        SyntaxHighlighter realce = SyntaxHighlighterFactory.getSyntaxHighlighter(tipo, getProject(), arquivo.getVirtualFile());
        assertNotNull("sem realce para " + tipo.getName(), realce);
        Lexer lexer = realce.getHighlightingLexer();
        lexer.start(arquivo.getText());
        List<String> escopos = new ArrayList<>();
        while (lexer.getTokenType() != null) {
            IElementType token = lexer.getTokenType();
            escopos.add(token.toString());
            lexer.advance();
        }
        assertTrue("sem palavra-chave em " + escopos,
                escopos.stream().anyMatch(e -> e.contains("keyword.control.gandr")));
    }

    public void testIconeDosArquivos() {
        PsiFile arquivo = myFixture.configureByText("ola.gandr", "escreva(\"oi\");\n");
        assertNotNull(new GandrIconeArquivo().getIcon(arquivo.getVirtualFile(), 0, getProject()));
        PsiFile outro = myFixture.configureByText("notas.txt", "oi");
        assertNull(new GandrIconeArquivo().getIcon(outro.getVirtualFile(), 0, getProject()));
    }

    public void testServidorDeLinguagemRegistrado() {
        assertNotNull("o LSP4IJ não conhece o servidor gandr",
                LanguageServersRegistry.getInstance().getServerDefinition("gandr"));
    }

    public void testOpcoesDeInicializacao() {
        GandrConfiguracao.definirNivel("");
        assertEquals(Map.of("dicas", Map.of("ativas", true)), GandrServidorLinguagem.Conexao.opcoes());
        GandrConfiguracao.definirNivel("intermediario");
        try {
            assertEquals("intermediario", GandrServidorLinguagem.Conexao.opcoes().get("nivel"));
        } finally {
            GandrConfiguracao.definirNivel("");
        }
    }

    public void testComandosDeExecucao() {
        GandrConfiguracaoExecucao config = (GandrConfiguracaoExecucao)
                GandrTipoExecucao.instancia().fabrica().createTemplateConfiguration(getProject());
        config.definirArquivo("/tmp/aula/ola.gandr");

        config.definirModo(GandrConfiguracaoExecucao.Modo.EXECUTAR);
        GeneralCommandLine linha = config.comando();
        assertEquals(List.of("gandr", "executar", "/tmp/aula/ola.gandr"), linha.getCommandLineList(null));
        assertEquals("/tmp/aula", linha.getWorkDirectory().getPath());

        config.definirModo(GandrConfiguracaoExecucao.Modo.PASSO_A_PASSO);
        config.definirArgumentos("--entrada \"3 4\"");
        assertEquals(List.of("gandr", "executar", "--passo-a-passo", "/tmp/aula/ola.gandr", "--entrada", "3 4"),
                config.comando().getCommandLineList(null));

        config.definirModo(GandrConfiguracaoExecucao.Modo.TESTAR);
        config.definirArquivo("");
        config.definirArgumentos("");
        assertEquals(List.of("gandr", "testar"), config.comando().getCommandLineList(null));
    }
}
