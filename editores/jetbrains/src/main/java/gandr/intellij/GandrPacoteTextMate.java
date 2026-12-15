package gandr.intellij;

import com.intellij.openapi.application.PathManager;
import com.intellij.openapi.diagnostic.Logger;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.List;
import org.jetbrains.plugins.textmate.api.TextMateBundleProvider;

/**
 * Entrega ao TextMate o pacote com as gramáticas do Gandr e dos dialetos. O
 * pacote vai dentro do .jar do plugin (montado pelo Gradle a partir de
 * editores/vscode) e é copiado para uma pasta do sistema da IDE, porque o
 * TextMate lê pastas.
 */
public final class GandrPacoteTextMate implements TextMateBundleProvider {
    private static final Logger LOG = Logger.getInstance(GandrPacoteTextMate.class);

    /** Arquivos do pacote, relativos a /textmate/gandr/ no .jar. */
    private static final List<String> ARQUIVOS = List.of(
            "package.json",
            "language-configuration.json",
            "language-configuration-visualg.json",
            "language-configuration-chaves.json",
            "syntaxes/gandr.tmLanguage.json",
            "syntaxes/visualg.tmLanguage.json",
            "syntaxes/portugol.tmLanguage.json",
            "syntaxes/delegua.tmLanguage.json");

    @Override
    public List<PluginBundle> getBundles() {
        try {
            return List.of(new PluginBundle("Gandr", extrair()));
        } catch (IOException e) {
            LOG.warn("não consegui preparar o pacote TextMate do Gandr", e);
            return List.of();
        }
    }

    private static Path extrair() throws IOException {
        String versao = GandrPacoteTextMate.class.getPackage().getImplementationVersion();
        Path destino = Path.of(PathManager.getSystemPath(), "gandr-textmate", versao == null ? "dev" : versao);
        for (String nome : ARQUIVOS) {
            Path alvo = destino.resolve(nome);
            Files.createDirectories(alvo.getParent());
            try (InputStream entrada = GandrPacoteTextMate.class.getResourceAsStream("/textmate/gandr/" + nome)) {
                if (entrada == null) {
                    throw new IOException("falta /textmate/gandr/" + nome + " no plugin");
                }
                Files.copy(entrada, alvo, StandardCopyOption.REPLACE_EXISTING);
            }
        }
        return destino;
    }
}
