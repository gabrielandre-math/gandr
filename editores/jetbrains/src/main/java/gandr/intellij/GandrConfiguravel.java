package gandr.intellij;

import com.intellij.openapi.options.Configurable;
import com.intellij.ui.components.JBTextField;
import com.intellij.util.ui.FormBuilder;
import javax.swing.JComponent;
import javax.swing.JPanel;
import org.jetbrains.annotations.Nls;
import org.jetbrains.annotations.Nullable;

/** Página Configurações > Ferramentas > Gandr. */
public final class GandrConfiguravel implements Configurable {
    private JBTextField executavel;
    private JBTextField nivel;

    @Override
    public @Nls String getDisplayName() {
        return "Gandr";
    }

    @Override
    public @Nullable JComponent createComponent() {
        executavel = new JBTextField();
        executavel.getEmptyText().setText("gandr (procurado no PATH)");
        nivel = new JBTextField();
        nivel.getEmptyText().setText("o nível padrão do Gandr");
        JPanel painel = FormBuilder.createFormBuilder()
                .addLabeledComponent("Executável do Gandr:", executavel)
                .addLabeledComponent("Nível (arquivos sem #nível):", nivel)
                .addComponentFillVertically(new JPanel(), 0)
                .getPanel();
        reset();
        return painel;
    }

    @Override
    public boolean isModified() {
        return !executavel.getText().trim().equals(valorExecutavel())
                || !nivel.getText().trim().equals(GandrConfiguracao.nivel());
    }

    @Override
    public void apply() {
        GandrConfiguracao.definirExecutavel(executavel.getText());
        GandrConfiguracao.definirNivel(nivel.getText());
    }

    @Override
    public void reset() {
        executavel.setText(valorExecutavel());
        nivel.setText(GandrConfiguracao.nivel());
    }

    private static String valorExecutavel() {
        String valor = GandrConfiguracao.executavel();
        return "gandr".equals(valor) ? "" : valor;
    }
}
