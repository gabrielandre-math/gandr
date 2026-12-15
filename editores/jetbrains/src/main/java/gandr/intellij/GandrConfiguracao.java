package gandr.intellij;

import com.intellij.ide.util.PropertiesComponent;
import com.intellij.openapi.util.text.StringUtil;

/** Configurações do plugin, guardadas no nível da IDE. */
public final class GandrConfiguracao {
    private static final String CHAVE_EXECUTAVEL = "gandr.executavel";
    private static final String CHAVE_NIVEL = "gandr.nivel";

    private GandrConfiguracao() {}

    /** Caminho do executável `gandr` (padrão: `gandr`, procurado no PATH). */
    public static String executavel() {
        String valor = PropertiesComponent.getInstance().getValue(CHAVE_EXECUTAVEL, "");
        return StringUtil.isEmptyOrSpaces(valor) ? "gandr" : valor.trim();
    }

    public static void definirExecutavel(String valor) {
        PropertiesComponent.getInstance().setValue(CHAVE_EXECUTAVEL, valor.trim(), "");
    }

    /** Nível para arquivos sem a diretiva #nível (vazio: o padrão do Gandr). */
    public static String nivel() {
        return PropertiesComponent.getInstance().getValue(CHAVE_NIVEL, "").trim();
    }

    public static void definirNivel(String valor) {
        PropertiesComponent.getInstance().setValue(CHAVE_NIVEL, valor.trim(), "");
    }
}
