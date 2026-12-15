package gandr.intellij;

import com.intellij.execution.actions.ConfigurationContext;
import com.intellij.execution.actions.LazyRunConfigurationProducer;
import com.intellij.execution.configurations.ConfigurationFactory;
import com.intellij.openapi.util.Ref;
import com.intellij.openapi.vfs.VirtualFile;
import com.intellij.psi.PsiElement;
import com.intellij.psi.PsiFile;
import org.jetbrains.annotations.NotNull;
import org.jetbrains.annotations.Nullable;

/**
 * Cria a configuração pelo menu de contexto ("Executar 'programa.gandr'"):
 * executar para programas, testar para arquivos *.teste.gandr.
 */
public final class GandrProdutorExecucao extends LazyRunConfigurationProducer<GandrConfiguracaoExecucao> {
    @Override
    public @NotNull ConfigurationFactory getConfigurationFactory() {
        return GandrTipoExecucao.instancia().fabrica();
    }

    @Override
    protected boolean setupConfigurationFromContext(
            @NotNull GandrConfiguracaoExecucao config,
            @NotNull ConfigurationContext contexto,
            @NotNull Ref<PsiElement> origem) {
        VirtualFile arquivo = arquivoDo(contexto);
        if (!GandrArquivos.eDoGandr(arquivo)) {
            return false;
        }
        config.definirArquivo(arquivo.getPath());
        config.definirModo(GandrArquivos.eDeTeste(arquivo)
                ? GandrConfiguracaoExecucao.Modo.TESTAR
                : GandrConfiguracaoExecucao.Modo.EXECUTAR);
        config.setGeneratedName();
        return true;
    }

    @Override
    public boolean isConfigurationFromContext(
            @NotNull GandrConfiguracaoExecucao config, @NotNull ConfigurationContext contexto) {
        VirtualFile arquivo = arquivoDo(contexto);
        return arquivo != null && arquivo.getPath().equals(config.arquivo());
    }

    private static @Nullable VirtualFile arquivoDo(ConfigurationContext contexto) {
        PsiElement elemento = contexto.getPsiLocation();
        if (elemento == null) {
            return null;
        }
        PsiFile arquivo = elemento.getContainingFile();
        return arquivo == null ? null : arquivo.getVirtualFile();
    }
}
