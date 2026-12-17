package gandr.intellij;

import com.intellij.testFramework.fixtures.BasePlatformTestCase;
import com.redhat.devtools.lsp4ij.server.StreamConnectionProvider;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.TimeUnit;
import org.eclipse.lsp4j.ClientCapabilities;
import org.eclipse.lsp4j.CodeAction;
import org.eclipse.lsp4j.CodeActionCapabilities;
import org.eclipse.lsp4j.CodeActionContext;
import org.eclipse.lsp4j.CodeActionKindCapabilities;
import org.eclipse.lsp4j.CodeActionLiteralSupportCapabilities;
import org.eclipse.lsp4j.CodeActionParams;
import org.eclipse.lsp4j.Command;
import org.eclipse.lsp4j.CompletionCapabilities;
import org.eclipse.lsp4j.CompletionItem;
import org.eclipse.lsp4j.CompletionItemCapabilities;
import org.eclipse.lsp4j.CompletionList;
import org.eclipse.lsp4j.CompletionParams;
import org.eclipse.lsp4j.DidOpenTextDocumentParams;
import org.eclipse.lsp4j.InitializeParams;
import org.eclipse.lsp4j.InitializeResult;
import org.eclipse.lsp4j.InitializedParams;
import org.eclipse.lsp4j.MessageActionItem;
import org.eclipse.lsp4j.MessageParams;
import org.eclipse.lsp4j.Position;
import org.eclipse.lsp4j.PublishDiagnosticsParams;
import org.eclipse.lsp4j.Range;
import org.eclipse.lsp4j.RenameCapabilities;
import org.eclipse.lsp4j.RenameParams;
import org.eclipse.lsp4j.ServerCapabilities;
import org.eclipse.lsp4j.ShowMessageRequestParams;
import org.eclipse.lsp4j.TextDocumentClientCapabilities;
import org.eclipse.lsp4j.TextDocumentIdentifier;
import org.eclipse.lsp4j.TextDocumentItem;
import org.eclipse.lsp4j.TextEdit;
import org.eclipse.lsp4j.WorkspaceEdit;
import org.eclipse.lsp4j.WorkspaceFolder;
import org.eclipse.lsp4j.jsonrpc.Launcher;
import org.eclipse.lsp4j.jsonrpc.messages.Either;
import org.eclipse.lsp4j.launch.LSPLauncher;
import org.eclipse.lsp4j.services.LanguageClient;
import org.eclipse.lsp4j.services.LanguageServer;

/**
 * O plugin conversando com o `gandr lsp` de verdade, pelo mesmo caminho do
 * LSP4IJ: a conexão do plugin abre o processo e a biblioteca lsp4j (a mesma
 * que o LSP4IJ usa) faz os pedidos. Precisa da variável GANDR_EXECUTAVEL com
 * o caminho do executável; sem ela o teste avisa e não roda (o CI compila o
 * gandr antes).
 */
public class GandrServidorRealTest extends BasePlatformTestCase {
    private static final long ESPERA = 60;

    public void testDiagnosticosAutocompletarCorrecoesERefatoracoes() throws Exception {
        String executavel = System.getenv("GANDR_EXECUTAVEL");
        if (executavel == null || executavel.isBlank()) {
            System.out.println("GANDR_EXECUTAVEL não definida: conversa com o servidor não testada");
            return;
        }
        GandrConfiguracao.definirExecutavel(executavel);
        Path pasta = Files.createTempDirectory("gandr-lsp");
        Path principal = pasta.resolve("principal.gandr");
        String texto = "var preco = 10;\nescreva(preco * 2 + 1);\nescreva(tamnho([1]));\n";
        Files.writeString(principal, texto);
        String uri = principal.toUri().toString();
        Path outro = pasta.resolve("completar.gandr");
        String textoOutro = "var preco = 10;\nesc\n";
        Files.writeString(outro, textoOutro);
        String uriOutro = outro.toUri().toString();

        StreamConnectionProvider conexao = new GandrServidorLinguagem().createConnectionProvider(getProject());
        conexao.start();
        try {
            Cliente cliente = new Cliente();
            Launcher<LanguageServer> lancador = LSPLauncher.createClientLauncher(
                    cliente, conexao.getInputStream(), conexao.getOutputStream());
            lancador.startListening();
            LanguageServer servidor = lancador.getRemoteProxy();

            InitializeParams inicio = new InitializeParams();
            inicio.setProcessId((int) ProcessHandle.current().pid());
            inicio.setWorkspaceFolders(List.of(new WorkspaceFolder(pasta.toUri().toString(), "aula")));
            inicio.setInitializationOptions(GandrServidorLinguagem.Conexao.opcoes());
            inicio.setCapabilities(capacidades());
            InitializeResult resultado = servidor.initialize(inicio).get(ESPERA, TimeUnit.SECONDS);
            ServerCapabilities cap = resultado.getCapabilities();
            assertNotNull("sem autocompletar", cap.getCompletionProvider());
            assertNotNull("sem ações de código", cap.getCodeActionProvider());
            assertNotNull("sem renomear", cap.getRenameProvider());
            assertNotNull("sem realce semântico", cap.getSemanticTokensProvider());
            assertNotNull("sem formatação", cap.getDocumentFormattingProvider());
            assertNotNull("sem dicas no texto", cap.getInlayHintProvider());
            assertNotNull("sem passar o mouse", cap.getHoverProvider());
            servidor.initialized(new InitializedParams());

            // diagnóstico: tamnho não existe
            servidor.getTextDocumentService().didOpen(new DidOpenTextDocumentParams(
                    new TextDocumentItem(uri, "gandr", 1, texto)));
            PublishDiagnosticsParams diag = cliente.diagnosticos(uri).get(ESPERA, TimeUnit.SECONDS);
            assertTrue("sem o erro de tamnho em " + diag.getDiagnostics(), diag.getDiagnostics().stream()
                    .anyMatch(d -> d.getMessage().contains("tamnho")));

            // correção pelo Alt+Enter: trocar por tamanho
            List<Either<Command, CodeAction>> correcoes = servidor.getTextDocumentService().codeAction(
                    new CodeActionParams(new TextDocumentIdentifier(uri), faixa(2, 8, 2, 14),
                            new CodeActionContext(diag.getDiagnostics()))).get(ESPERA, TimeUnit.SECONDS);
            CodeAction troca = correcoes.stream().filter(Either::isRight).map(Either::getRight)
                    .filter(a -> a.getTitle().contains("tamanho")).findFirst().orElse(null);
            assertNotNull("sem a correção de tamnho em " + titulos(correcoes), troca);
            assertEquals("quickfix", troca.getKind());

            // refatoração: extrair variável da expressão selecionada
            CodeActionContext soRefatorar = new CodeActionContext(List.of());
            soRefatorar.setOnly(List.of("refactor"));
            List<Either<Command, CodeAction>> refatoracoes = servidor.getTextDocumentService().codeAction(
                    new CodeActionParams(new TextDocumentIdentifier(uri), faixa(1, 8, 1, 21), soRefatorar))
                    .get(ESPERA, TimeUnit.SECONDS);
            assertTrue("sem Extrair variável em " + titulos(refatoracoes),
                    titulos(refatoracoes).contains("Extrair variável"));

            // renomear (Shift+F6)
            WorkspaceEdit edicao = servidor.getTextDocumentService().rename(
                    new RenameParams(new TextDocumentIdentifier(uri), new Position(0, 5), "valor"))
                    .get(ESPERA, TimeUnit.SECONDS);
            List<TextEdit> trocas = edicao.getChanges().get(uri);
            assertEquals(2, trocas.size());
            assertEquals("valor", trocas.get(0).getNewText());

            // autocompletar
            servidor.getTextDocumentService().didOpen(new DidOpenTextDocumentParams(
                    new TextDocumentItem(uriOutro, "gandr", 1, textoOutro)));
            Either<List<CompletionItem>, CompletionList> completar = servidor.getTextDocumentService().completion(
                    new CompletionParams(new TextDocumentIdentifier(uriOutro), new Position(1, 3)))
                    .get(ESPERA, TimeUnit.SECONDS);
            List<CompletionItem> itens = completar.isLeft() ? completar.getLeft() : completar.getRight().getItems();
            assertTrue("sem escreva no autocompletar", itens.stream().anyMatch(i -> "escreva".equals(i.getLabel())));
            assertTrue("sem a variável preco no autocompletar",
                    itens.stream().anyMatch(i -> "preco".equals(i.getLabel())));

            servidor.shutdown().get(ESPERA, TimeUnit.SECONDS);
            servidor.exit();
        } finally {
            conexao.stop();
            GandrConfiguracao.definirExecutavel("");
        }
    }

    private static Range faixa(int l1, int c1, int l2, int c2) {
        return new Range(new Position(l1, c1), new Position(l2, c2));
    }

    private static List<String> titulos(List<Either<Command, CodeAction>> acoes) {
        return acoes.stream().map(a -> a.isRight() ? a.getRight().getTitle() : a.getLeft().getTitle()).toList();
    }

    /** O que o LSP4IJ declara de mais importante para estes pedidos. */
    private static ClientCapabilities capacidades() {
        CompletionItemCapabilities item = new CompletionItemCapabilities(true);
        CodeActionCapabilities acoes = new CodeActionCapabilities(new CodeActionLiteralSupportCapabilities(
                new CodeActionKindCapabilities(List.of("quickfix", "refactor", "refactor.extract",
                        "refactor.inline", "refactor.rewrite", "source"))), false);
        TextDocumentClientCapabilities texto = new TextDocumentClientCapabilities();
        texto.setCompletion(new CompletionCapabilities(item));
        texto.setCodeAction(acoes);
        texto.setRename(new RenameCapabilities(true, false));
        ClientCapabilities cap = new ClientCapabilities();
        cap.setTextDocument(texto);
        return cap;
    }

    /** Cliente mínimo: guarda os diagnósticos de cada arquivo. */
    static final class Cliente implements LanguageClient {
        private final Map<String, CompletableFuture<PublishDiagnosticsParams>> diagnosticos = new ConcurrentHashMap<>();

        CompletableFuture<PublishDiagnosticsParams> diagnosticos(String uri) {
            return diagnosticos.computeIfAbsent(uri, u -> new CompletableFuture<>());
        }

        @Override
        public void publishDiagnostics(PublishDiagnosticsParams params) {
            if (!params.getDiagnostics().isEmpty()) {
                diagnosticos(params.getUri()).complete(params);
            }
        }

        @Override
        public void telemetryEvent(Object objeto) {}

        @Override
        public void showMessage(MessageParams mensagem) {}

        @Override
        public CompletableFuture<MessageActionItem> showMessageRequest(ShowMessageRequestParams pedido) {
            return CompletableFuture.completedFuture(null);
        }

        @Override
        public void logMessage(MessageParams mensagem) {}
    }
}
