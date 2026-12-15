package gandr.intellij;

import com.intellij.openapi.fileChooser.FileChooserDescriptorFactory;
import com.intellij.openapi.options.SettingsEditor;
import com.intellij.openapi.ui.ComboBox;
import com.intellij.openapi.ui.TextFieldWithBrowseButton;
import com.intellij.ui.components.JBTextField;
import com.intellij.util.ui.FormBuilder;
import javax.swing.JComponent;
import org.jetbrains.annotations.NotNull;

/** Formulário da configuração de execução do Gandr. */
final class GandrEditorExecucao extends SettingsEditor<GandrConfiguracaoExecucao> {
    private final ComboBox<GandrConfiguracaoExecucao.Modo> modo =
            new ComboBox<>(GandrConfiguracaoExecucao.Modo.values());
    private final TextFieldWithBrowseButton arquivo = new TextFieldWithBrowseButton();
    private final JBTextField argumentos = new JBTextField();
    private final TextFieldWithBrowseButton pasta = new TextFieldWithBrowseButton();

    GandrEditorExecucao() {
        arquivo.addBrowseFolderListener(null, FileChooserDescriptorFactory.createSingleFileOrFolderDescriptor());
        pasta.addBrowseFolderListener(null, FileChooserDescriptorFactory.createSingleFolderDescriptor());
        argumentos.getEmptyText().setText("por exemplo: --filtro soma");
    }

    @Override
    protected void resetEditorFrom(@NotNull GandrConfiguracaoExecucao config) {
        modo.setSelectedItem(config.modo());
        arquivo.setText(config.arquivo());
        argumentos.setText(config.argumentos());
        pasta.setText(config.pasta());
    }

    @Override
    protected void applyEditorTo(@NotNull GandrConfiguracaoExecucao config) {
        config.definirModo((GandrConfiguracaoExecucao.Modo) modo.getSelectedItem());
        config.definirArquivo(arquivo.getText().trim());
        config.definirArgumentos(argumentos.getText());
        config.definirPasta(pasta.getText().trim());
    }

    @Override
    protected @NotNull JComponent createEditor() {
        return FormBuilder.createFormBuilder()
                .addLabeledComponent("Ação:", modo)
                .addLabeledComponent("Arquivo (ou pasta, para testar):", arquivo)
                .addLabeledComponent("Argumentos:", argumentos)
                .addLabeledComponent("Pasta de trabalho:", pasta)
                .getPanel();
    }
}
