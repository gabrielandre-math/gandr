package gandr.intellij;

import com.intellij.execution.ExecutionException;
import com.intellij.execution.Executor;
import com.intellij.execution.configurations.CommandLineState;
import com.intellij.execution.configurations.ConfigurationFactory;
import com.intellij.execution.configurations.GeneralCommandLine;
import com.intellij.execution.configurations.LocatableConfigurationBase;
import com.intellij.execution.configurations.RunConfiguration;
import com.intellij.execution.configurations.RunProfileState;
import com.intellij.execution.configurations.RuntimeConfigurationError;
import com.intellij.execution.configurations.RuntimeConfigurationException;
import com.intellij.execution.process.KillableColoredProcessHandler;
import com.intellij.execution.process.ProcessHandler;
import com.intellij.execution.process.ProcessTerminatedListener;
import com.intellij.execution.runners.ExecutionEnvironment;
import com.intellij.openapi.options.SettingsEditor;
import com.intellij.openapi.project.Project;
import com.intellij.openapi.util.JDOMExternalizerUtil;
import com.intellij.openapi.util.text.StringUtil;
import com.intellij.util.execution.ParametersListUtil;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import org.jdom.Element;
import org.jetbrains.annotations.NotNull;
import org.jetbrains.annotations.Nullable;

/**
 * Uma configuração de execução do Gandr: `gandr executar ARQUIVO`,
 * `gandr executar --passo-a-passo ARQUIVO` ou `gandr testar [CAMINHO]`.
 */
public final class GandrConfiguracaoExecucao extends LocatableConfigurationBase<Object> {
    /** O que a configuração faz. */
    public enum Modo {
        EXECUTAR("Executar"),
        PASSO_A_PASSO("Executar passo a passo"),
        TESTAR("Testar");

        final String rotulo;

        Modo(String rotulo) {
            this.rotulo = rotulo;
        }

        @Override
        public String toString() {
            return rotulo;
        }
    }

    private String arquivo = "";
    private String argumentos = "";
    private String pasta = "";
    private Modo modo = Modo.EXECUTAR;

    GandrConfiguracaoExecucao(Project projeto, ConfigurationFactory fabrica, String nome) {
        super(projeto, fabrica, nome);
    }

    public String arquivo() {
        return arquivo;
    }

    public void definirArquivo(String valor) {
        arquivo = valor == null ? "" : valor;
    }

    public String argumentos() {
        return argumentos;
    }

    public void definirArgumentos(String valor) {
        argumentos = valor == null ? "" : valor;
    }

    public String pasta() {
        return pasta;
    }

    public void definirPasta(String valor) {
        pasta = valor == null ? "" : valor;
    }

    public Modo modo() {
        return modo;
    }

    public void definirModo(Modo valor) {
        modo = valor == null ? Modo.EXECUTAR : valor;
    }

    @Override
    public @NotNull SettingsEditor<? extends RunConfiguration> getConfigurationEditor() {
        return new GandrEditorExecucao();
    }

    @Override
    public void checkConfiguration() throws RuntimeConfigurationException {
        if (modo != Modo.TESTAR && StringUtil.isEmptyOrSpaces(arquivo)) {
            throw new RuntimeConfigurationError("Escolha o arquivo do programa.");
        }
    }

    @Override
    public @Nullable String suggestedName() {
        if (StringUtil.isEmptyOrSpaces(arquivo)) {
            return modo == Modo.TESTAR ? "Testes do projeto" : null;
        }
        String nome = new File(arquivo).getName();
        return switch (modo) {
            case EXECUTAR -> nome;
            case PASSO_A_PASSO -> nome + " (passo a passo)";
            case TESTAR -> "Testes de " + nome;
        };
    }

    /** O comando que a configuração roda. */
    GeneralCommandLine comando() {
        List<String> partes = new ArrayList<>();
        partes.add(GandrConfiguracao.executavel());
        switch (modo) {
            case EXECUTAR -> partes.add("executar");
            case PASSO_A_PASSO -> {
                partes.add("executar");
                partes.add("--passo-a-passo");
            }
            case TESTAR -> partes.add("testar");
        }
        if (!StringUtil.isEmptyOrSpaces(arquivo)) {
            partes.add(arquivo);
        }
        partes.addAll(ParametersListUtil.parse(argumentos));
        GeneralCommandLine linha = new GeneralCommandLine(partes).withCharset(StandardCharsets.UTF_8);
        String trabalho = pasta;
        if (StringUtil.isEmptyOrSpaces(trabalho)) {
            trabalho = !StringUtil.isEmptyOrSpaces(arquivo) && modo != Modo.TESTAR
                    ? new File(arquivo).getParent()
                    : getProject().getBasePath();
        }
        if (trabalho != null) {
            linha.withWorkDirectory(trabalho);
        }
        return linha;
    }

    @Override
    public @Nullable RunProfileState getState(@NotNull Executor executor, @NotNull ExecutionEnvironment ambiente) {
        return new CommandLineState(ambiente) {
            @Override
            protected @NotNull ProcessHandler startProcess() throws ExecutionException {
                ProcessHandler processo = new KillableColoredProcessHandler(comando());
                ProcessTerminatedListener.attach(processo);
                return processo;
            }
        };
    }

    @Override
    public void readExternal(@NotNull Element elemento) {
        super.readExternal(elemento);
        arquivo = StringUtil.notNullize(JDOMExternalizerUtil.readField(elemento, "arquivo"));
        argumentos = StringUtil.notNullize(JDOMExternalizerUtil.readField(elemento, "argumentos"));
        pasta = StringUtil.notNullize(JDOMExternalizerUtil.readField(elemento, "pasta"));
        String valor = JDOMExternalizerUtil.readField(elemento, "modo");
        try {
            modo = valor == null ? Modo.EXECUTAR : Modo.valueOf(valor);
        } catch (IllegalArgumentException e) {
            modo = Modo.EXECUTAR;
        }
    }

    @Override
    public void writeExternal(@NotNull Element elemento) {
        super.writeExternal(elemento);
        JDOMExternalizerUtil.writeField(elemento, "arquivo", arquivo);
        JDOMExternalizerUtil.writeField(elemento, "argumentos", argumentos);
        JDOMExternalizerUtil.writeField(elemento, "pasta", pasta);
        JDOMExternalizerUtil.writeField(elemento, "modo", modo.name());
    }
}
