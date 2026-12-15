package gandr.intellij;

import com.intellij.openapi.vfs.VirtualFile;
import java.util.Set;
import org.jetbrains.annotations.Nullable;

/** Extensões dos arquivos que o executável `gandr` entende. */
public final class GandrArquivos {
    /** O Gandr e os dialetos que ele traduz (VisuAlg, Portugol e outra linguagem). */
    public static final Set<String> EXTENSOES = Set.of("gandr", "alg", "por", "compat");

    private GandrArquivos() {}

    public static boolean eDoGandr(@Nullable VirtualFile arquivo) {
        return arquivo != null
                && !arquivo.isDirectory()
                && arquivo.getExtension() != null
                && EXTENSOES.contains(arquivo.getExtension());
    }

    /** Arquivos de teste: `*.teste.gandr`. */
    public static boolean eDeTeste(@Nullable VirtualFile arquivo) {
        return eDoGandr(arquivo) && arquivo.getName().endsWith(".teste.gandr");
    }
}
