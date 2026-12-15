package gandr.intellij;

import com.intellij.ide.FileIconProvider;
import com.intellij.openapi.project.Project;
import com.intellij.openapi.vfs.VirtualFile;
import javax.swing.Icon;
import org.jetbrains.annotations.NotNull;
import org.jetbrains.annotations.Nullable;

/**
 * Ícone dos arquivos .gandr. O tipo de arquivo em si vem do pacote TextMate
 * (veja {@link GandrPacoteTextMate}): um tipo de arquivo próprio tiraria o
 * realce TextMate, que só vale para o tipo de arquivo do TextMate.
 */
public final class GandrIconeArquivo implements FileIconProvider {
    @Override
    public @Nullable Icon getIcon(@NotNull VirtualFile arquivo, int flags, @Nullable Project projeto) {
        return "gandr".equals(arquivo.getExtension()) ? GandrIcones.ARQUIVO : null;
    }
}
