package gandr.intellij;

import com.intellij.openapi.util.IconLoader;
import javax.swing.Icon;

/** Ícones do plugin, desenhados a partir de assets/marca.png. */
public final class GandrIcones {
    /** 16x16, com as variantes @2x e _dark ao lado. */
    public static final Icon ARQUIVO = IconLoader.getIcon("/icons/gandr.png", GandrIcones.class);

    private GandrIcones() {}
}
