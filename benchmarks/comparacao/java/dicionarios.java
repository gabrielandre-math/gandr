// Mesmo programa de benchmarks/dicionarios.gandr.
import java.util.HashMap;

public class dicionarios {
    public static void main(String[] args) {
        HashMap<Long, Long> quadrados = new HashMap<>();
        for (long i = 0; i < 400000; i++) {
            quadrados.put(i, i * i);
        }
        long soma = 0;
        for (long i = 0; i < 400000; i++) {
            soma = soma + quadrados.get(i) % 1000;
        }
        HashMap<String, Long> contagem = new HashMap<>();
        String[] palavras = {"sol", "mar", "céu", "rio", "lua", "sal", "pão", "chá"};
        for (long i = 0; i < 1400000; i++) {
            String p = palavras[(int) ((i * 7 + i / 3) % 8)];
            contagem.put(p, contagem.getOrDefault(p, 0L) + 1);
        }
        System.out.println(soma + " " + quadrados.size() + " " + contagem.get("sol") + " "
                + contagem.get("chá") + " " + (contagem.containsKey("mar") ? "verdadeiro" : "falso"));
    }
}
