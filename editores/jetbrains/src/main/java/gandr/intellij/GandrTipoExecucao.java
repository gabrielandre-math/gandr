package gandr.intellij;

import com.intellij.execution.configurations.ConfigurationFactory;
import com.intellij.execution.configurations.ConfigurationTypeBase;
import com.intellij.execution.configurations.ConfigurationTypeUtil;
import com.intellij.execution.configurations.RunConfiguration;
import com.intellij.openapi.project.Project;
import org.jetbrains.annotations.NotNull;

/** Tipo de configuração de execução "Gandr" (Executar > Editar configurações). */
public final class GandrTipoExecucao extends ConfigurationTypeBase {
    public static final String ID = "GandrExecucao";

    public GandrTipoExecucao() {
        super(ID, "Gandr", "Executa ou testa um programa Gandr", GandrIcones.ARQUIVO);
        addFactory(new Fabrica(this));
    }

    public static GandrTipoExecucao instancia() {
        return ConfigurationTypeUtil.findConfigurationType(GandrTipoExecucao.class);
    }

    public ConfigurationFactory fabrica() {
        return getConfigurationFactories()[0];
    }

    static final class Fabrica extends ConfigurationFactory {
        Fabrica(GandrTipoExecucao tipo) {
            super(tipo);
        }

        @Override
        public @NotNull String getId() {
            return "Gandr";
        }

        @Override
        public @NotNull RunConfiguration createTemplateConfiguration(@NotNull Project projeto) {
            return new GandrConfiguracaoExecucao(projeto, this, "Gandr");
        }
    }
}
