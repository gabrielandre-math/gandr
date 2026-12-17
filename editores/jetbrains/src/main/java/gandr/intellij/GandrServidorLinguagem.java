package gandr.intellij;

import com.intellij.execution.configurations.GeneralCommandLine;
import com.intellij.openapi.project.Project;
import com.intellij.openapi.vfs.VirtualFile;
import com.redhat.devtools.lsp4ij.LanguageServerFactory;
import com.redhat.devtools.lsp4ij.server.OSProcessStreamConnectionProvider;
import com.redhat.devtools.lsp4ij.server.StreamConnectionProvider;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.LinkedHashMap;
import java.util.Map;
import org.jetbrains.annotations.NotNull;
import org.jetbrains.annotations.Nullable;

/**
 * Servidor de linguagem do Gandr pelo LSP4IJ: roda `gandr lsp` e conversa
 * pela entrada e saída padrão.
 */
public final class GandrServidorLinguagem implements LanguageServerFactory {
    @Override
    public @NotNull StreamConnectionProvider createConnectionProvider(@NotNull Project projeto) {
        GeneralCommandLine comando = new GeneralCommandLine(GandrConfiguracao.executavel(), "lsp")
                .withCharset(StandardCharsets.UTF_8);
        String base = projeto.getBasePath();
        if (base != null && Files.isDirectory(Path.of(base))) {
            comando.withWorkDirectory(base);
        }
        return new Conexao(comando);
    }

    /**
     * As opções de inicialização (`nivel` e `dicas`) vão no `initialize`. As
     * versões do LSP4IJ diferem no tipo do parâmetro deste método (VirtualFile
     * ou URI); as duas formas estão aqui, e vale a que a versão instalada usar.
     */
    static final class Conexao extends OSProcessStreamConnectionProvider {
        Conexao(GeneralCommandLine comando) {
            super(comando);
        }

        public @Nullable Object getInitializationOptions(@Nullable VirtualFile raiz) {
            return opcoes();
        }

        public @Nullable Object getInitializationOptions(@Nullable URI raiz) {
            return opcoes();
        }

        static Map<String, Object> opcoes() {
            Map<String, Object> opcoes = new LinkedHashMap<>();
            String nivel = GandrConfiguracao.nivel();
            if (!nivel.isEmpty()) {
                opcoes.put("nivel", nivel);
            }
            opcoes.put("dicas", Map.of("ativas", true));
            return opcoes;
        }
    }
}
