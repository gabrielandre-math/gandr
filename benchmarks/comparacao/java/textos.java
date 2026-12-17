// Mesmo programa de benchmarks/textos.gandr.
import java.util.ArrayList;

public class textos {
    public static void main(String[] args) {
        ArrayList<String> partes = new ArrayList<>();
        for (int i = 1; i <= 200000; i++) {
            partes.add("item " + i);
        }
        String junto = String.join(",", partes);
        String[] pedacos = junto.split(",", -1);
        long vogais = 0;
        String frase = "o rato roeu a roupa do rei de roma".repeat(20000);
        for (int k = 0; k < frase.length(); k++) {
            if ("aeiou".indexOf(frase.charAt(k)) >= 0) {
                vogais += 1;
            }
        }
        String s = "";
        for (int i = 1; i <= 20000; i++) {
            s = s + (i % 10);
        }
        long maiusc = 0;
        for (String p : pedacos) {
            if (p.toUpperCase().startsWith("ITEM 1")) {
                maiusc += 1;
            }
        }
        System.out.println(junto.length() + " " + pedacos.length + " " + vogais + " " + s.length() + " " + maiusc);
    }
}
