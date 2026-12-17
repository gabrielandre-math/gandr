// Apoio da tradução do Gandr para Java (Java 21 ou mais novo).
//
// O programa traduzido usa os tipos e as coleções do próprio Java (long,
// double, String, List, Map, Set). Este arquivo guarda só o que o Java não
// tem pronto do mesmo jeito: mostrar valores como o Gandr mostra, ler da
// entrada, as tuplas, os intervalos e os erros com os nomes do Gandr.
//
// Para compilar e rodar: javac *.java && java Principal

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.math.BigDecimal;
import java.math.BigInteger;
import java.math.RoundingMode;
import java.nio.charset.StandardCharsets;
import java.text.Normalizer;
import java.util.*;
import java.util.function.*;
import java.util.stream.Collectors;

public final class Gandr {
    private Gandr() {
    }

    static {
        // a saída em UTF-8 em qualquer sistema, como o Gandr
        System.setOut(new PrintStream(System.out, true, StandardCharsets.UTF_8));
    }

    // ----- exibição ------------------------------------------------------------------

    private static final IdentityHashMap<Object, Long> NUMEROS = new IdentityHashMap<>();

    /** O valor como o `escreva` do Gandr mostra. */
    public static String texto(Object v) {
        return exibir(v, false, new IdentityHashMap<>());
    }

    /** Um real como o Gandr mostra: `2.0`, `0.1`, `1.5e-30`. */
    public static String texto(double r) {
        if (Double.isNaN(r)) {
            return "NaN";
        }
        if (Double.isInfinite(r)) {
            return r > 0 ? "infinito" : "-infinito";
        }
        if (r == Math.rint(r) && Math.abs(r) < 1e16) {
            return String.format(Locale.ROOT, "%.1f", r);
        }
        BigDecimal d = new BigDecimal(Double.toString(r)).stripTrailingZeros();
        String s = d.toPlainString();
        if (s.length() < 24) {
            return s.contains(".") ? s : s + ".0";
        }
        BigDecimal limpo = d;
        String digitos = limpo.unscaledValue().abs().toString();
        int e10 = digitos.length() - limpo.scale() - 1;
        String mant = digitos.charAt(0) + (digitos.length() > 1 ? "." + digitos.substring(1) : "");
        return (r < 0 ? "-" : "") + mant + "e" + e10;
    }

    /** Um `float` como o Gandr mostra (com a precisão do float). */
    public static String texto(float r) {
        if (Float.isNaN(r) || Float.isInfinite(r) || (r == Math.rint(r) && Math.abs(r) < 1e7)) {
            return texto((double) r);
        }
        return texto(Double.parseDouble(Float.toString(r)));
    }

    public static String texto(boolean b) {
        return b ? "verdadeiro" : "falso";
    }

    public static String texto(long n) {
        return Long.toString(n);
    }

    public static String texto(char c) {
        return String.valueOf(c);
    }

    public static String texto(String s) {
        return s == null ? "nulo" : s;
    }

    static String aspas(String t) {
        StringBuilder r = new StringBuilder("\"");
        for (int i = 0; i < t.length(); i++) {
            char c = t.charAt(i);
            switch (c) {
                case '\\' -> r.append("\\\\");
                case '"' -> r.append("\\\"");
                case '\n' -> r.append("\\n");
                case '\t' -> r.append("\\t");
                case '\r' -> r.append("\\r");
                case '\0' -> r.append("\\0");
                default -> {
                    if (c < 0x20 || c == 0x7f) {
                        r.append(String.format("\\u{%x}", (int) c));
                    } else {
                        r.append(c);
                    }
                }
            }
        }
        return r.append('"').toString();
    }

    private static String exibir(Object v, boolean dentro, IdentityHashMap<Object, Boolean> caminho) {
        if (v == null) {
            return "nulo";
        }
        if (v instanceof Boolean b) {
            return texto((boolean) b);
        }
        if (v instanceof Double d) {
            return texto((double) d);
        }
        if (v instanceof Float f) {
            return texto((float) f);
        }
        if (v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte
                || v instanceof BigInteger) {
            return v.toString();
        }
        if (v instanceof BigDecimal d) {
            // o decimal mostra as casas que tem, como foi escrito: 19.90
            return d.toPlainString();
        }
        if (v instanceof Character c) {
            return dentro ? "`" + c + "`" : String.valueOf(c);
        }
        if (v instanceof String s) {
            return dentro ? aspas(s) : s;
        }
        if (v instanceof Enum<?> e) {
            return e.name();
        }
        if (caminho.containsKey(v)) {
            if (v instanceof List) {
                return "[...]";
            }
            if (v instanceof Map) {
                return "{...}";
            }
            if (v instanceof Set) {
                return "#{...}";
            }
            return v.getClass().getSimpleName() + "(...)";
        }
        caminho.put(v, true);
        try {
            if (v instanceof List<?> l) {
                return "[" + l.stream().map(x -> exibir(x, true, caminho)).collect(Collectors.joining(", ")) + "]";
            }
            if (v instanceof Map<?, ?> m) {
                if (m.isEmpty()) {
                    return "{:}";
                }
                StringJoiner j = new StringJoiner(", ", "{", "}");
                for (Map.Entry<?, ?> e : m.entrySet()) {
                    j.add(exibir(e.getKey(), true, caminho) + ": " + exibir(e.getValue(), true, caminho));
                }
                return j.toString();
            }
            if (v instanceof Set<?> s) {
                return "#{" + s.stream().map(x -> exibir(x, true, caminho)).collect(Collectors.joining(", ")) + "}";
            }
            if (v instanceof Tupla t) {
                List<Object> itens = t.itens();
                String s = itens.stream().map(x -> exibir(x, true, caminho)).collect(Collectors.joining(", "));
                return "(" + s + (itens.size() == 1 ? "," : "") + ")";
            }
            if (v instanceof Intervalo i) {
                return i.toString();
            }
            if (v instanceof Erro e) {
                return e.toString();
            }
            if (temParaTexto(v)) {
                return v.toString();
            }
            if (v instanceof Record r) {
                RecordComponent[] cs = r.getClass().getRecordComponents();
                if (cs.length == 0 && r.getClass().getInterfaces().length > 0) {
                    return r.getClass().getSimpleName();
                }
                StringJoiner j = new StringJoiner(", ", r.getClass().getSimpleName() + "(", ")");
                for (RecordComponent c : cs) {
                    try {
                        c.getAccessor().setAccessible(true);
                        j.add(c.getName() + ": " + exibir(c.getAccessor().invoke(r), true, caminho));
                    } catch (ReflectiveOperationException e) {
                        j.add(c.getName());
                    }
                }
                return j.toString();
            }
            if (v instanceof Function || v instanceof Supplier || v instanceof Runnable || v instanceof Consumer
                    || v instanceof BiFunction || v instanceof BiConsumer) {
                return "<função anônima>";
            }
            Long n = NUMEROS.computeIfAbsent(v, k -> (long) NUMEROS.size() + 1);
            return "<" + v.getClass().getSimpleName() + " #" + n + ">";
        } finally {
            caminho.remove(v);
        }
    }

    private static boolean temParaTexto(Object v) {
        try {
            Method m = v.getClass().getMethod("toString");
            Class<?> dono = m.getDeclaringClass();
            if (dono.isRecord()) {
                // o `toString` que o Java gera para o registro é `final`; o
                // que vem de um `paraTexto` do programa não é
                return !java.lang.reflect.Modifier.isFinal(m.getModifiers());
            }
            return dono != Object.class && dono != Record.class;
        } catch (NoSuchMethodException e) {
            return false;
        }
    }

    /** `${x:.2}`: o número com `n` casas e vírgula decimal. */
    public static String casas(double x, long n) {
        return new BigDecimal(x).setScale((int) n, RoundingMode.HALF_EVEN).toPlainString().replace('.', ',');
    }

    /** `formatar(x)`, `formatar(x, casas: 2)`, `formatar(x, 2, largura: 8)`. */
    public static String formatar(double x) {
        return texto(x).replace('.', ',');
    }

    public static String formatar(double x, long casas) {
        return casas(x, Math.max(0, Math.min(20, casas)));
    }

    public static String formatar(double x, long casas, long largura) {
        String s = formatar(x, casas);
        return s.length() < largura ? " ".repeat((int) largura - s.length()) + s : s;
    }

    // ----- entrada -------------------------------------------------------------------

    private static BufferedReader entrada;

    private static String ler(String mensagem) {
        if (mensagem != null) {
            System.out.print(mensagem);
            System.out.flush();
        }
        if (entrada == null) {
            entrada = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        }
        String linha;
        try {
            linha = entrada.readLine();
        } catch (IOException e) {
            linha = null;
        }
        if (linha == null) {
            throw new Erro("a entrada acabou: o programa pediu um valor, mas não há mais nada para ler");
        }
        return linha.endsWith("\r") ? linha.substring(0, linha.length() - 1) : linha;
    }

    /** `leia()`: uma linha da entrada. */
    public static String leia() {
        return ler(null);
    }

    public static String leia(String mensagem) {
        return ler(mensagem);
    }

    static Long lerInteiro(String t) {
        t = t.strip().replace("_", "");
        if (t.startsWith("+")) {
            t = t.substring(1);
        }
        if (!t.matches("-?[0-9]+")) {
            return null;
        }
        try {
            return Long.parseLong(t);
        } catch (NumberFormatException e) {
            return null;
        }
    }

    static Double lerReal(String t) {
        t = t.strip();
        if (t.isEmpty()) {
            return null;
        }
        if (t.contains(",") && !t.contains(".")) {
            t = t.replace(',', '.');
        }
        t = t.replace("_", "");
        if (!t.matches("[+-]?([0-9]+\\.?[0-9]*|\\.[0-9]+)([eE][+-]?[0-9]+)?")) {
            return null;
        }
        return Double.parseDouble(t);
    }

    /** `leia.inteiro()`: pede de novo até vir um número inteiro. */
    public static long leiaInteiro() {
        return leiaInteiro(null);
    }

    public static long leiaInteiro(String mensagem) {
        while (true) {
            String linha = ler(mensagem);
            Long n = lerInteiro(linha);
            if (n != null) {
                return n;
            }
            System.out.println("\"" + linha.strip() + "\" não é um número inteiro. Tente de novo.");
        }
    }

    /** `leia.real()`: aceita vírgula ou ponto. */
    public static double leiaReal() {
        return leiaReal(null);
    }

    public static double leiaReal(String mensagem) {
        while (true) {
            String linha = ler(mensagem);
            Double x = lerReal(linha);
            if (x != null) {
                return x;
            }
            System.out.println("\"" + linha.strip() + "\" não é um número. Tente de novo.");
        }
    }

    public static List<Long> leiaInteiros() {
        return leiaInteiros(null);
    }

    public static List<Long> leiaInteiros(String mensagem) {
        while (true) {
            String linha = ler(mensagem);
            List<Long> r = new ArrayList<>();
            boolean ok = true;
            for (String parte : linha.strip().split("[\\s,;]+")) {
                if (parte.isEmpty()) {
                    continue;
                }
                Long n = lerInteiro(parte);
                if (n == null) {
                    ok = false;
                    break;
                }
                r.add(n);
            }
            if (ok) {
                return r;
            }
            System.out.println("\"" + linha.strip() + "\" não é uma lista de inteiros. Tente de novo.");
        }
    }

    public static List<Double> leiaReais() {
        return leiaReais(null);
    }

    public static List<Double> leiaReais(String mensagem) {
        while (true) {
            String linha = ler(mensagem);
            List<Double> r = new ArrayList<>();
            boolean ok = true;
            for (String parte : linha.strip().split("[\\s;]+")) {
                if (parte.isEmpty()) {
                    continue;
                }
                Double x = lerReal(parte);
                if (x == null) {
                    ok = false;
                    break;
                }
                r.add(x);
            }
            if (ok) {
                return r;
            }
            System.out.println("\"" + linha.strip() + "\" não é uma lista de números. Tente de novo.");
        }
    }

    // ----- conversões ----------------------------------------------------------------

    /** `inteiro(texto)`: o número escrito no texto. */
    public static long inteiro(String t) {
        Long n = lerInteiro(t);
        if (n == null) {
            throw new ErroDeConversão("não dá para converter " + aspas(t) + " em inteiro");
        }
        return n;
    }

    /** `inteiro(real)`: corta a parte fracionária. */
    public static long inteiro(double x) {
        if (Double.isNaN(x) || Double.isInfinite(x)) {
            throw new ErroDeConversão("não dá para converter " + texto(x) + " em inteiro");
        }
        return (long) x;
    }

    public static long inteiro(char c) {
        if (!Character.isDigit(c)) {
            throw new ErroDeConversão("o caractere `" + c + "` não é um dígito");
        }
        return Character.digit(c, 10);
    }

    public static long inteiro(boolean b) {
        return b ? 1 : 0;
    }

    /** `inteiro.de(texto)`: o número, ou nulo. */
    public static Long inteiroDe(String t) {
        return lerInteiro(t);
    }

    /** `real(texto)`: aceita vírgula ou ponto. */
    public static double real(String t) {
        Double x = lerReal(t);
        if (x == null) {
            throw new ErroDeConversão("não dá para converter " + aspas(t) + " em real");
        }
        return x;
    }

    public static Double realDe(String t) {
        return lerReal(t);
    }

    public static boolean lógico(String v) {
        String t = v.strip().toLowerCase(Locale.ROOT);
        return switch (t) {
            case "verdadeiro", "sim", "v", "s", "1", "true" -> true;
            case "falso", "não", "nao", "n", "f", "0", "false", "" -> false;
            default -> throw new ErroDeConversão("não dá para converter " + aspas(v) + " em lógico");
        };
    }

    /** Conferência de faixa dos tipos com tamanho (`int`, `byte`...). */
    public static long faixa(String tipo, long v) {
        long[] f = switch (tipo) {
            case "int" -> new long[] {Integer.MIN_VALUE, Integer.MAX_VALUE};
            case "short" -> new long[] {Short.MIN_VALUE, Short.MAX_VALUE};
            case "byte" -> new long[] {0, 255};
            case "sbyte" -> new long[] {-128, 127};
            case "ushort" -> new long[] {0, 65535};
            case "uint" -> new long[] {0, 4294967295L};
            default -> null;
        };
        if (f != null && (v < f[0] || v > f[1])) {
            throw new ErroAritmético("estouro: " + v + " não cabe em " + tipo + " (" + f[0] + " a " + f[1] + ")");
        }
        return v;
    }

    public static double faixa(String tipo, double v) {
        if (tipo.equals("float") && Double.isFinite(v) && Math.abs(v) > 3.4028234663852886e38) {
            throw new ErroAritmético("estouro: " + texto(v) + " não cabe em float (até cerca de 3.4e38)");
        }
        return v;
    }

    // ----- números -------------------------------------------------------------------

    /** `base ** expoente` entre inteiros. */
    public static long potencia(long base, long expoente) {
        if (expoente < 0) {
            throw new ErroAritmético("expoente negativo em potência de inteiros");
        }
        long r = 1;
        while (expoente > 0) {
            if ((expoente & 1) == 1) {
                r = Math.multiplyExact(r, base);
            }
            expoente >>= 1;
            if (expoente > 0) {
                base = Math.multiplyExact(base, base);
            }
        }
        return r;
    }

    /** `arredondar(x)`: o meio vai para longe do zero (2.5 dá 3.0). */
    public static double arredondar(double x) {
        return Math.floor(Math.abs(x) + 0.5) * (x >= 0 ? 1 : -1);
    }

    public static double arredondar(double x, long casas) {
        if (casas == 0) {
            return arredondar(x);
        }
        double f = Math.pow(10.0, Math.max(-15, Math.min(15, casas)));
        double y = x * f;
        y = Math.floor(Math.abs(y) + 0.5) * (y >= 0 ? 1 : -1);
        return y / f;
    }

    public static double raiz(double x) {
        if (x < 0) {
            throw new ErroDeValor("raiz de número negativo: " + texto(x));
        }
        return Math.sqrt(x);
    }

    /** `a % b` entre reais (o resto tem o sinal de `a`). */
    public static double resto(double a, double b) {
        return b == 0 ? Double.NaN : a % b;
    }

    // ----- coleções ------------------------------------------------------------------

    /** Um vetor que aceita `nulo` entre os itens. */
    @SafeVarargs
    public static <T> List<T> lista(T... itens) {
        // `lista(null)` chega aqui como um vetor nulo, não como um item nulo
        if (itens == null) {
            List<T> v = new ArrayList<>();
            v.add(null);
            return v;
        }
        return new ArrayList<>(Arrays.asList(itens));
    }

    /** Um par chave e valor para montar dicionários com `mapa`. */
    public static <K, V> Map.Entry<K, V> par(K chave, V valor) {
        return new AbstractMap.SimpleEntry<>(chave, valor);
    }

    /** Um dicionário que guarda a ordem em que as chaves entraram. */
    @SafeVarargs
    public static <K, V> Map<K, V> mapa(Map.Entry<K, V>... pares) {
        Map<K, V> m = new LinkedHashMap<>();
        for (Map.Entry<K, V> p : pares) {
            m.put(p.getKey(), p.getValue());
        }
        return m;
    }

    /** Um conjunto que guarda a ordem em que os itens entraram. */
    @SafeVarargs
    public static <T> Set<T> conjunto(T... itens) {
        if (itens == null) {
            Set<T> c = new LinkedHashSet<>();
            c.add(null);
            return c;
        }
        return new LinkedHashSet<>(Arrays.asList(itens));
    }

    /** `v[i]` com posição negativa contando do fim, como no Gandr. */
    public static <T> T em(List<T> v, long i) {
        return v.get(posicao(v.size(), i));
    }

    static int posicao(int tamanho, long i) {
        long p = i < 0 ? tamanho + i : i;
        if (p < 0 || p >= tamanho) {
            throw new ErroDeÍndice("posição " + i + " fora dos limites: o vetor tem " + tamanho
                    + " elementos (posições 0 a " + (tamanho - 1) + ")");
        }
        return (int) p;
    }

    /** `d[chave]`: a chave precisa existir. */
    public static <K, V> V em(Map<K, V> d, K chave) {
        if (!d.containsKey(chave)) {
            throw new ErroDeChave("a chave " + exibir(chave, true, new IdentityHashMap<>()) + " não existe no dicionário");
        }
        return d.get(chave);
    }

    /** `alvo[chave] = valor` quando `alvo` é de tipo aberto. */
    @SuppressWarnings("unchecked")
    public static void definirValor(Object alvo, Object chave, Object valor) {
        if (alvo instanceof Map<?, ?> m) {
            ((Map<Object, Object>) m).put(chave, valor);
            return;
        }
        if (alvo instanceof List<?> l && chave instanceof Number n) {
            ((List<Object>) l).set(posicao(l.size(), n.longValue()), valor);
            return;
        }
        if (alvo == null) {
            throw new ErroDeTipo("não dá para usar [] em nulo");
        }
        throw new ErroDeTipo("não dá para mudar o valor de [] num valor " + tipoDe(alvo));
    }

    /** `x[i]` num valor sem tipo conhecido: vetor, dicionário, texto ou tupla. */
    @SuppressWarnings("unchecked")
    public static Object emValor(Object alvo, Object chave) {
        if (alvo instanceof Map<?, ?> m) {
            return em((Map<Object, Object>) m, chave);
        }
        if (alvo instanceof List<?> l && chave instanceof Number n) {
            return l.get(posicao(l.size(), n.longValue()));
        }
        if (alvo instanceof String t && chave instanceof Number n) {
            return em(t, n.longValue());
        }
        if (alvo instanceof Tupla t && chave instanceof Number n) {
            List<Object> itens = t.itens();
            return itens.get(posicao(itens.size(), n.longValue()));
        }
        if (alvo == null) {
            throw new ErroDeTipo("não dá para usar [] em nulo");
        }
        throw new ErroDeTipo("não dá para usar [] com " + exibir(chave, true, new IdentityHashMap<>()) + " num valor "
                + alvo.getClass().getSimpleName());
    }

    /** `t[i]`: o caractere na posição `i`, contando letras como o aluno vê. */
    public static char em(String t, long i) {
        if (simples(t)) {
            return t.charAt(posicao(t.length(), i));
        }
        List<String> g = graf(t);
        return umChar(g.get(posicao(g.size(), i)));
    }

    /** `v[i:j]` e `t[i:j]`, com limites negativos contando do fim. */
    public static <T> List<T> fatia(List<T> v, Long inicio, Long fim) {
        int n = v.size();
        int a = limite(n, inicio, 0);
        int b = limite(n, fim, n);
        return new ArrayList<>(a < b ? v.subList(a, b) : List.of());
    }

    public static String fatia(String t, Long inicio, Long fim) {
        if (simples(t)) {
            int n = t.length();
            int a = limite(n, inicio, 0);
            int b = limite(n, fim, n);
            return a < b ? t.substring(a, b) : "";
        }
        List<String> g = graf(t);
        int n = g.size();
        int a = limite(n, inicio, 0);
        int b = limite(n, fim, n);
        return a < b ? String.join("", g.subList(a, b)) : "";
    }

    /** `a + b` de vetores: um vetor novo, com os dois em ordem. */
    public static <T> List<T> concatenar(List<? extends T> a, List<? extends T> b) {
        List<T> r = new ArrayList<>(a.size() + b.size());
        r.addAll(a);
        r.addAll(b);
        return r;
    }

    /** `para x em v` com `v` de tipo aberto: o que o valor tem para percorrer. */
    @SuppressWarnings("unchecked")
    public static Iterable<Object> iteravel(Object o) {
        if (o == null) throw new ErroDeNulo("não dá para percorrer um valor nulo");
        if (o instanceof Map<?, ?> m) return (Iterable<Object>) (Iterable<?>) new ArrayList<>(m.keySet());
        if (o instanceof Iterable<?> i) return (Iterable<Object>) i;
        if (o instanceof String t) return new ArrayList<>(caracteres(t));
        if (o instanceof Tupla t) return t.itens();
        throw new ErroDeTipo("um valor " + tipoDe(o) + " não dá para percorrer");
    }

    /** `v[i:j:p]`: as posições que a fatia com passo visita, na ordem. */
    static int[] posicoesFatia(int n, Long inicio, Long fim, Long passo) {
        long p = passo == null ? 1 : passo;
        if (p == 0) {
            throw new ErroDeValor("passo zero na fatia");
        }
        List<Integer> saida = new ArrayList<>();
        if (p > 0) {
            long i = inicio == null ? 0 : ajustarFatia(n, inicio, 0, n);
            long j = fim == null ? n : ajustarFatia(n, fim, 0, n);
            for (long k = i; k < j; k += p) {
                saida.add((int) k);
            }
        } else {
            long i = inicio == null ? n - 1 : ajustarFatia(n, inicio, -1, n - 1);
            long j = fim == null ? -1 : ajustarFatia(n, fim, -1, n - 1);
            for (long k = i; k > j; k += p) {
                saida.add((int) k);
            }
        }
        int[] r = new int[saida.size()];
        for (int k = 0; k < r.length; k++) {
            r[k] = saida.get(k);
        }
        return r;
    }

    private static long ajustarFatia(int n, long p, long baixo, long alto) {
        long q = p < 0 ? p + n : p;
        return Math.max(baixo, Math.min(alto, q));
    }

    public static <T> List<T> fatia(List<T> v, Long inicio, Long fim, Long passo) {
        List<T> r = new ArrayList<>();
        for (int k : posicoesFatia(v.size(), inicio, fim, passo)) {
            r.add(v.get(k));
        }
        return r;
    }

    public static String fatia(String t, Long inicio, Long fim, Long passo) {
        List<String> g = simples(t) ? null : graf(t);
        int n = g == null ? t.length() : g.size();
        StringBuilder r = new StringBuilder();
        for (int k : posicoesFatia(n, inicio, fim, passo)) {
            if (g == null) {
                r.append(t.charAt(k));
            } else {
                r.append(g.get(k));
            }
        }
        return r.toString();
    }

    /** Fatia de tupla: o tipo da tupla que sai vem de quem recebe. */
    public static Tupla fatia(Tupla t, Long inicio, Long fim, Long passo) {
        List<Object> itens = t.itens();
        List<Object> r = new ArrayList<>();
        for (int k : posicoesFatia(itens.size(), inicio, fim, passo)) {
            r.add(itens.get(k));
        }
        return tupla(r);
    }

    private static int limite(int n, Long i, int padrao) {
        if (i == null) {
            return padrao;
        }
        long p = i < 0 ? n + i : i;
        return (int) Math.max(0, Math.min(n, p));
    }

    /** `máximo(v)` e `mínimo(v)` de uma coleção. */
    public static <T extends Comparable<? super T>> T máximo(Collection<T> v) {
        if (v.isEmpty()) {
            throw new ErroDeValor("máximo de um vetor vazio");
        }
        return Collections.max(v);
    }

    public static <T extends Comparable<? super T>> T mínimo(Collection<T> v) {
        if (v.isEmpty()) {
            throw new ErroDeValor("mínimo de um vetor vazio");
        }
        return Collections.min(v);
    }

    /** O vetor ao contrário, sem mudar o original. */
    public static <T> List<T> invertido(List<T> v) {
        List<T> r = new ArrayList<>(v);
        Collections.reverse(r);
        return r;
    }

    /** O vetor em ordem, sem mudar o original. */
    public static <T extends Comparable<? super T>> List<T> ordenado(Collection<T> v) {
        List<T> r = new ArrayList<>(v);
        Collections.sort(r);
        return r;
    }

    public static <T> List<T> ordenado(Collection<T> v, Comparator<? super T> c) {
        List<T> r = new ArrayList<>(v);
        r.sort(c);
        return r;
    }

    /** Pares (posição, item) para `para cada (i, x) em enumerar(v)`. */
    public static <T> List<Tupla2<Long, T>> enumerar(List<T> v) {
        List<Tupla2<Long, T>> r = new ArrayList<>();
        for (int i = 0; i < v.size(); i++) {
            r.add(new Tupla2<>((long) i, v.get(i)));
        }
        return r;
    }

    public static <A, B> List<Tupla2<A, B>> zipar(List<A> a, List<B> b) {
        List<Tupla2<A, B>> r = new ArrayList<>();
        for (int i = 0; i < Math.min(a.size(), b.size()); i++) {
            r.add(new Tupla2<>(a.get(i), b.get(i)));
        }
        return r;
    }

    /** Os pares (chave, valor) de um dicionário, para `para cada (k, v) em d`. */
    public static <K, V> List<Tupla2<K, V>> pares(Map<K, V> d) {
        List<Tupla2<K, V>> r = new ArrayList<>();
        for (Map.Entry<K, V> e : d.entrySet()) {
            r.add(new Tupla2<>(e.getKey(), e.getValue()));
        }
        return r;
    }

    /** Os caracteres de um texto, para `para cada c em t`. */
    public static List<Character> caracteres(String t) {
        List<Character> r = new ArrayList<>();
        if (simples(t)) {
            for (char c : t.toCharArray()) {
                r.add(c);
            }
            return r;
        }
        for (String g : graf(t)) {
            r.add(umChar(g));
        }
        return r;
    }

    /** `v.remover(i)`: tira e devolve o item da posição `i`. */
    public static <T> T removerEm(List<T> v, long i) {
        return v.remove(posicao(v.size(), i));
    }

    /** `v.removerÚltimo()`. */
    public static <T> T removerÚltimo(List<T> v) {
        if (v.isEmpty()) {
            throw new ErroDeÍndice("removerÚltimo de um vetor vazio");
        }
        return v.remove(v.size() - 1);
    }

    /** `v.juntar(", ")`: os itens como texto, com o separador entre eles. */
    public static String juntar(Collection<?> v, String separador) {
        return v.stream().map(Gandr::texto).collect(Collectors.joining(separador));
    }

    /** Soma de inteiros e de reais. */
    public static long somar(Collection<Long> v) {
        long s = 0;
        for (long x : v) {
            s += x;
        }
        return s;
    }

    public static BigInteger somarGrandes(Collection<BigInteger> v) {
        BigInteger s = BigInteger.ZERO;
        for (BigInteger x : v) {
            s = s.add(x);
        }
        return s;
    }

    public static double somarReais(Collection<Double> v) {
        double s = 0;
        for (double x : v) {
            s += x;
        }
        return s;
    }

    /**
     * Uma cópia funda: vetores, dicionários e conjuntos de dentro também são
     * copiados. Uma parte que aparece duas vezes vira uma cópia só, e um ciclo
     * da original vira um ciclo da cópia.
     */
    public static <T> T clonar(T v) {
        return clonar(v, new IdentityHashMap<>());
    }

    @SuppressWarnings("unchecked")
    private static <T> T clonar(T v, IdentityHashMap<Object, Object> feitas) {
        if (v == null) {
            return null;
        }
        Object pronta = feitas.get(v);
        if (pronta != null) {
            return (T) pronta;
        }
        if (v instanceof List<?> l) {
            List<Object> r = new ArrayList<>();
            feitas.put(v, r);
            for (Object x : l) {
                r.add(clonar(x, feitas));
            }
            return (T) r;
        }
        if (v instanceof Map<?, ?> m) {
            Map<Object, Object> r = new LinkedHashMap<>();
            feitas.put(v, r);
            for (Map.Entry<?, ?> e : m.entrySet()) {
                r.put(e.getKey(), clonar(e.getValue(), feitas));
            }
            return (T) r;
        }
        if (v instanceof Set<?> s) {
            Set<Object> r = new LinkedHashSet<>(s);
            feitas.put(v, r);
            return (T) r;
        }
        return v;
    }

    /** `vetor(n, valor)`: `n` cópias do valor. */
    public static <T> List<T> vetor(long n, T valor) {
        List<T> r = new ArrayList<>();
        for (long i = 0; i < n; i++) {
            r.add(clonar(valor));
        }
        return r;
    }

    // ----- textos --------------------------------------------------------------------

    /** `t.tamanho()`: quantas letras o texto tem (como o aluno conta, sem as marcas de acento soltas). */
    public static long tamanho(String t) {
        return texto_tamanho(t);
    }

    /** `t.dividir(sep)`: as partes entre os separadores; sem separador, as palavras. */
    public static List<String> dividir(String t, String separador) {
        if (separador.isEmpty()) {
            return caracteres(t).stream().map(String::valueOf).collect(Collectors.toCollection(ArrayList::new));
        }
        return new ArrayList<>(Arrays.asList(t.split(java.util.regex.Pattern.quote(separador), -1)));
    }

    public static List<String> dividir(String t) {
        String s = t.strip();
        return s.isEmpty() ? new ArrayList<>() : new ArrayList<>(Arrays.asList(s.split("\\s+")));
    }

    /** `t.inverter()`. */
    public static String inverter(String t) {
        return texto_inverter(t);
    }

    /** `t.capitalizar()`: a primeira letra maiúscula. */
    public static String capitalizar(String t) {
        return t.isEmpty() ? t : t.substring(0, 1).toUpperCase(Locale.ROOT) + t.substring(1);
    }

    /** `t.contar(parte)`: quantas vezes a parte aparece, sem sobrepor. */
    public static long contar(String t, String parte) {
        if (parte.isEmpty()) {
            return t.length() + 1;
        }
        long n = 0;
        int i = 0;
        while ((i = t.indexOf(parte, i)) >= 0) {
            n++;
            i += parte.length();
        }
        return n;
    }

    /** `t.completarEsquerda(n, c)` e `t.completarDireita(n, c)`. */
    public static String completarEsquerda(String t, long n, String c) {
        StringBuilder r = new StringBuilder();
        while (r.length() + t.length() < n) {
            r.append(c);
        }
        return r + t;
    }

    public static String completarDireita(String t, long n, String c) {
        StringBuilder r = new StringBuilder(t);
        while (r.length() < n) {
            r.append(c);
        }
        return r.toString();
    }

    // ----- igualdade e ordem ---------------------------------------------------------

    /** `a == b` do Gandr entre valores de qualquer tipo (números iguais de tipos diferentes também). */
    public static boolean igual(Object a, Object b) {
        return igual(a, b, null);
    }

    /**
     * A igualdade do Gandr: números pelo valor, coleções item a item. Um par de
     * coleções que volta a aparecer (coleções com ciclos) conta como igual, e a
     * comparação termina.
     */
    private static boolean igual(Object a, Object b, IdentityHashMap<Object, Set<Object>> vistos) {
        if (a == b) {
            return true;
        }
        if (a == null || b == null) {
            return false;
        }
        if (a instanceof Number x && b instanceof Number y && !(a instanceof BigDecimal) && !(b instanceof BigDecimal)) {
            if (a instanceof BigInteger || b instanceof BigInteger) {
                if ((a instanceof Double || a instanceof Float) || (b instanceof Double || b instanceof Float)) {
                    return x.doubleValue() == y.doubleValue();
                }
                return new BigInteger(x.toString()).equals(new BigInteger(y.toString()));
            }
            if ((a instanceof Double || a instanceof Float) || (b instanceof Double || b instanceof Float)) {
                return x.doubleValue() == y.doubleValue();
            }
            return x.longValue() == y.longValue();
        }
        boolean lista = a instanceof List<?> && b instanceof List<?>;
        boolean mapa = a instanceof Map<?, ?> && b instanceof Map<?, ?>;
        boolean tupla = a instanceof Tupla && b instanceof Tupla;
        if (!lista && !mapa && !tupla) {
            return Objects.equals(a, b);
        }
        if (vistos == null) {
            vistos = new IdentityHashMap<>();
        }
        Set<Object> pares = vistos.computeIfAbsent(a, k -> Collections.newSetFromMap(new IdentityHashMap<>()));
        if (!pares.add(b)) {
            return true;
        }
        if (lista || tupla) {
            List<?> x = lista ? (List<?>) a : ((Tupla) a).itens();
            List<?> y = lista ? (List<?>) b : ((Tupla) b).itens();
            if (x.size() != y.size()) {
                return false;
            }
            for (int i = 0; i < x.size(); i++) {
                if (!igual(x.get(i), y.get(i), vistos)) {
                    return false;
                }
            }
            return true;
        }
        Map<?, ?> x = (Map<?, ?>) a;
        Map<?, ?> y = (Map<?, ?>) b;
        if (x.size() != y.size()) {
            return false;
        }
        for (Map.Entry<?, ?> e : x.entrySet()) {
            if (!y.containsKey(e.getKey()) || !igual(e.getValue(), y.get(e.getKey()), vistos)) {
                return false;
            }
        }
        return true;
    }

    /** Compara dois valores comparáveis: negativo, zero ou positivo. */
    @SuppressWarnings("unchecked")
    public static int comparar(Object a, Object b) {
        return ORDEM.compare(a, b);
    }

    /** `x!`: o valor de um opcional que não pode ser nulo. */
    public static <T> T desembrulhar(T v) {
        if (v == null) {
            throw new ErroDeNulo("o valor é nulo");
        }
        return v;
    }

    /** `afirme cond` e `afirme cond, "mensagem"`. */
    public static void afirmar(boolean cond) {
        if (!cond) {
            throw new ErroDeAsserção("asserção falhou");
        }
    }

    public static void afirmar(boolean cond, String mensagem) {
        if (!cond) {
            throw new ErroDeAsserção("asserção falhou: " + mensagem);
        }
    }

    // ----- biblioteca: o nome segue o do apoio do Python (`texto_maiúsculo`) --------

    private static <T> T p(T v, T padrao) {
        return v == null ? padrao : v;
    }

    public static void escreva(Object v) {
        System.out.println(texto(v));
    }

    // entrada
    public static String leia_inteiro_texto(String m) {
        return ler(m);
    }

    public static long leia_inteiro() {
        return leiaInteiro();
    }

    public static long leia_inteiro(String m) {
        return leiaInteiro(m);
    }

    public static double leia_real() {
        return leiaReal();
    }

    public static double leia_real(String m) {
        return leiaReal(m);
    }

    public static List<Long> leia_inteiros() {
        return leiaInteiros();
    }

    public static List<Long> leia_inteiros(String m) {
        return leiaInteiros(m);
    }

    public static List<Double> leia_reais() {
        return leiaReais();
    }

    public static List<Double> leia_reais(String m) {
        return leiaReais(m);
    }

    // conversões
    public static long inteiro(Object v) {
        if (v instanceof Long n) {
            return n;
        }
        if (v instanceof BigDecimal d) {
            return inteiro(d);
        }
        if (v instanceof Number n) {
            return inteiro(n.doubleValue());
        }
        if (v instanceof String s) {
            return inteiro(s);
        }
        if (v instanceof Character c) {
            return inteiro((char) c);
        }
        if (v instanceof Boolean b) {
            return b ? 1 : 0;
        }
        throw new ErroDeConversão("não dá para converter " + texto(v) + " em inteiro");
    }

    public static long inteiro(long n) {
        return n;
    }

    public static Long inteiro_de(String t) {
        return inteiroDe(t);
    }

    public static Double real_de(String t) {
        return realDe(t);
    }

    public static double real(long n) {
        return n;
    }

    public static double real(double x) {
        return x;
    }

    public static double real(Object v) {
        if (v instanceof Number n) {
            return n.doubleValue();
        }
        if (v instanceof String s) {
            return real(s);
        }
        if (v instanceof Character c) {
            return real(String.valueOf(c));
        }
        throw new ErroDeConversão("não dá para converter " + texto(v) + " em real");
    }

    public static char caractere(long codigo) {
        return (char) codigo;
    }

    public static boolean lógico(Object v) {
        if (v == null) {
            return false;
        }
        if (v instanceof Boolean b) {
            return b;
        }
        if (v instanceof String s) {
            return lógico(s);
        }
        if (v instanceof Number n) {
            return n.doubleValue() != 0;
        }
        if (v instanceof Collection<?> c) {
            return !c.isEmpty();
        }
        if (v instanceof Map<?, ?> m) {
            return !m.isEmpty();
        }
        return true;
    }

    public static long longo(Object v) {
        return inteiro(v);
    }

    public static double número(Object v) {
        return real(v);
    }

    public static BigInteger inteiroGrande(Object v) {
        if (v instanceof BigInteger b) {
            return b;
        }
        if (v instanceof BigDecimal d) {
            return inteiroGrande(d);
        }
        if (v instanceof Number n) {
            return BigInteger.valueOf(n.longValue());
        }
        return new BigInteger(texto(v).trim());
    }

    // ----- decimal: até 28 dígitos exatos, como o `decimal` do C# -------------------

    private static final int DIGITOS_DECIMAL = 28;

    private static Erro estouroDecimal() {
        return new Erro("estouro de decimal: o resultado passa de 28 dígitos");
    }

    private static int digitos(BigInteger m) {
        return m.signum() == 0 ? 1 : m.abs().toString().length();
    }

    /** Arredonda tirando `k` dígitos, com o par mais próximo no empate. */
    private static BigInteger arredondarDigitos(BigInteger m, int k, boolean restoExtra) {
        if (k == 0) {
            return m;
        }
        BigInteger p = BigInteger.TEN.pow(k);
        BigInteger[] qr = m.divideAndRemainder(p);
        BigInteger q = qr[0];
        int c = qr[1].abs().multiply(BigInteger.TWO).compareTo(p);
        boolean sobe = c > 0 || (c == 0 && (restoExtra || q.testBit(0)));
        return sobe ? q.add(BigInteger.valueOf(m.signum() < 0 ? -1 : 1)) : q;
    }

    /** `m / 10^casas` com até 28 dígitos; estoura se a parte inteira não couber. */
    private static BigDecimal decNovo(BigInteger m, int casas, boolean restoExtra) {
        int excesso = Math.max(0, digitos(m) - DIGITOS_DECIMAL);
        int corte = Math.max(excesso, Math.max(0, casas - DIGITOS_DECIMAL));
        if (corte > casas) {
            throw estouroDecimal();
        }
        if (corte > 0 || restoExtra) {
            m = arredondarDigitos(m, corte, restoExtra);
        }
        casas -= corte;
        if (digitos(m) > DIGITOS_DECIMAL) {
            if (casas == 0) {
                throw estouroDecimal();
            }
            return decNovo(m, casas, false);
        }
        return new BigDecimal(m, casas);
    }

    private static BigDecimal decAjustar(BigDecimal d) {
        if (d.scale() < 0) {
            d = d.setScale(0);
        }
        return decNovo(d.unscaledValue(), d.scale(), false);
    }

    /** `decimal(x)`: de inteiro, inteiro grande, real (pelo texto mais curto) ou texto. */
    public static BigDecimal decimal(Object v) {
        if (v == null) {
            throw new ErroDeNulo("decimal() de um valor nulo");
        }
        if (v instanceof BigDecimal d) {
            return d;
        }
        if (v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte) {
            return BigDecimal.valueOf(((Number) v).longValue());
        }
        if (v instanceof BigInteger g) {
            return decNovo(g, 0, false);
        }
        if (v instanceof Double || v instanceof Float) {
            double x = ((Number) v).doubleValue();
            if (Double.isNaN(x) || Double.isInfinite(x)) {
                throw new ErroDeConversão(texto(x) + " não vira decimal");
            }
            BigDecimal d = new BigDecimal(Double.toString(x)).stripTrailingZeros();
            return decAjustar(d);
        }
        if (v instanceof String t) {
            return decimalDeTexto(t);
        }
        throw new ErroDeTipo("decimal() converte números e textos, mas recebeu " + tipoDe(v));
    }

    public static BigDecimal decimal(long n) {
        return BigDecimal.valueOf(n);
    }

    public static BigDecimal decimal(double x) {
        return decimal((Object) x);
    }

    private static BigDecimal decimalDeTexto(String texto) {
        String t = texto.trim().replace(',', '.');
        int ponto = t.indexOf('.');
        String inteira = ponto < 0 ? t : t.substring(0, ponto);
        String frac = ponto < 0 ? "" : t.substring(ponto + 1);
        boolean ok = frac.chars().allMatch(c -> (c >= '0' && c <= '9') || c == '_');
        String semSinal = inteira.replaceFirst("^[-+]+", "");
        if (semSinal.isEmpty() && frac.isEmpty()) {
            ok = false;
        }
        if (semSinal.isEmpty()) {
            inteira = inteira + "0";
        }
        frac = frac.replace("_", "");
        String digitosTexto = (inteira + frac).replace("_", "");
        if (ok && !digitosTexto.matches("[-+]?[0-9]+")) {
            ok = false;
        }
        if (!ok) {
            throw new ErroDeConversão("não dá para converter " + aspas(texto) + " em decimal");
        }
        return decNovo(new BigInteger(digitosTexto), frac.length(), false);
    }

    public static BigDecimal decSomar(BigDecimal a, BigDecimal b) {
        int c = Math.max(a.scale(), b.scale());
        return decNovo(a.setScale(c).unscaledValue().add(b.setScale(c).unscaledValue()), c, false);
    }

    public static BigDecimal decSubtrair(BigDecimal a, BigDecimal b) {
        return decSomar(a, b.negate());
    }

    public static BigDecimal decMultiplicar(BigDecimal a, BigDecimal b) {
        return decNovo(a.unscaledValue().multiply(b.unscaledValue()), a.scale() + b.scale(), false);
    }

    /** Divisão com até 28 dígitos significativos, sem zeros à direita. */
    public static BigDecimal decDividir(BigDecimal a, BigDecimal b) {
        if (b.signum() == 0) {
            throw new ErroAritmético("divisão por zero");
        }
        if (a.signum() == 0) {
            return BigDecimal.ZERO;
        }
        int k = Math.max(0, DIGITOS_DECIMAL + 2 + digitos(b.unscaledValue()) - digitos(a.unscaledValue()));
        int casas = a.scale() - b.scale();
        if (casas + k < 0) {
            k = -casas;
        }
        BigInteger[] qr = a.unscaledValue().multiply(BigInteger.TEN.pow(k)).divideAndRemainder(b.unscaledValue());
        BigDecimal d = decNovo(qr[0], casas + k, qr[1].signum() != 0);
        while (d.scale() > 0) {
            BigInteger[] x = d.unscaledValue().divideAndRemainder(BigInteger.TEN);
            if (x[1].signum() != 0) {
                break;
            }
            d = new BigDecimal(x[0], d.scale() - 1);
        }
        return d;
    }

    /** Resto da divisão truncada, com o sinal do dividendo. */
    public static BigDecimal decResto(BigDecimal a, BigDecimal b) {
        if (b.signum() == 0) {
            throw new ErroAritmético("divisão por zero");
        }
        int c = Math.max(a.scale(), b.scale());
        return new BigDecimal(a.setScale(c).unscaledValue().remainder(b.setScale(c).unscaledValue()), c);
    }

    public static BigDecimal decPotencia(BigDecimal base, long e) {
        BigDecimal r = BigDecimal.ONE;
        BigDecimal b = base;
        long n = Math.abs(e);
        while (n > 0) {
            if ((n & 1) == 1) {
                r = decMultiplicar(r, b);
            }
            n >>= 1;
            if (n > 0) {
                b = decMultiplicar(b, b);
            }
        }
        return e < 0 ? decDividir(BigDecimal.ONE, r) : r;
    }

    public static long inteiro(BigDecimal d) {
        BigInteger t = d.setScale(0, RoundingMode.DOWN).toBigInteger();
        if (t.bitLength() > 63) {
            throw new ErroAritmético("estouro: o número não cabe em inteiro");
        }
        return t.longValue();
    }

    public static double real(BigDecimal d) {
        return Double.parseDouble(d.toPlainString());
    }

    public static BigInteger inteiroGrande(BigDecimal d) {
        return d.setScale(0, RoundingMode.DOWN).toBigInteger();
    }

    public static BigDecimal absoluto(BigDecimal d) {
        return d.abs();
    }

    public static BigDecimal somarDecimais(Collection<BigDecimal> v) {
        BigDecimal t = BigDecimal.ZERO;
        for (BigDecimal x : v) {
            t = decSomar(t, x);
        }
        return t;
    }

    public static String formatar(double x, Long casas, Long largura) {
        String s = casas == null ? formatar(x) : formatar(x, (long) casas);
        if (largura != null) {
            while (s.length() < largura) {
                s = " " + s;
            }
        }
        return s;
    }

    public static String formatar(double x, Long casas) {
        return formatar(x, casas, null);
    }

    // números e coleções
    @SafeVarargs
    public static <T extends Comparable<? super T>> T máximo(T primeiro, T... resto) {
        T r = primeiro;
        for (T x : resto) {
            if (x.compareTo(r) > 0) {
                r = x;
            }
        }
        return r;
    }

    @SafeVarargs
    public static <T extends Comparable<? super T>> T mínimo(T primeiro, T... resto) {
        T r = primeiro;
        for (T x : resto) {
            if (x.compareTo(r) < 0) {
                r = x;
            }
        }
        return r;
    }

    public static double máximo(double a, double b) {
        return Math.max(a, b);
    }

    public static double mínimo(double a, double b) {
        return Math.min(a, b);
    }

    public static long máximo(long a, long b) {
        return Math.max(a, b);
    }

    public static long mínimo(long a, long b) {
        return Math.min(a, b);
    }

    public static long absoluto(long x) {
        return Math.abs(x);
    }

    public static double absoluto(double x) {
        return Math.abs(x);
    }

    public static long tamanho(Collection<?> v) {
        return v.size();
    }

    public static long tamanho(Map<?, ?> v) {
        return v.size();
    }

    public static long tamanho(Tupla t) {
        return t.itens().size();
    }

    public static long tamanho(Intervalo i) {
        return i.tamanho();
    }

    public static long tamanho(Object v) {
        if (v instanceof String s) {
            return tamanho(s);
        }
        if (v instanceof Collection<?> c) {
            return c.size();
        }
        if (v instanceof Map<?, ?> m) {
            return m.size();
        }
        if (v instanceof Tupla t) {
            return tamanho(t);
        }
        if (v instanceof Intervalo i) {
            return i.tamanho();
        }
        throw new ErroDeTipo("tamanho de um valor que não é coleção nem texto");
    }

    public static Intervalo intervalo(long inicio, long fim) {
        return new Intervalo(inicio, fim, false, 1);
    }

    public static <T> Set<T> conjunto(Collection<T> v) {
        return new LinkedHashSet<>(v);
    }

    public static <T> Set<T> conjunto() {
        return new LinkedHashSet<>();
    }

    public static <K, V> Map<K, V> dicionário() {
        return new LinkedHashMap<>();
    }

    public static <K, V> Map<K, V> dicionário(Collection<Tupla2<K, V>> pares) {
        Map<K, V> d = new LinkedHashMap<>();
        for (Tupla2<K, V> t : pares) {
            d.put(t.item1(), t.item2());
        }
        return d;
    }

    @SuppressWarnings("unchecked")
    private static final Comparator<Object> ORDEM = (a, b) -> {
        if (a instanceof Number x && b instanceof Number y) {
            return Double.compare(x.doubleValue(), y.doubleValue());
        }
        if (a instanceof Tupla x && b instanceof Tupla y) {
            List<Object> u = tupla_paraVetor(x);
            List<Object> w = tupla_paraVetor(y);
            for (int i = 0; i < Math.min(u.size(), w.size()); i++) {
                int c = Gandr.ORDEM.compare(u.get(i), w.get(i));
                if (c != 0) {
                    return c;
                }
            }
            return Integer.compare(u.size(), w.size());
        }
        if (a instanceof List<?> x && b instanceof List<?> y) {
            for (int i = 0; i < Math.min(x.size(), y.size()); i++) {
                int c = Gandr.ORDEM.compare(x.get(i), y.get(i));
                if (c != 0) {
                    return c;
                }
            }
            return Integer.compare(x.size(), y.size());
        }
        return ((Comparable<Object>) a).compareTo(b);
    };

    public static <T> List<T> ordenado(Collection<T> v, Function<? super T, ?> chave) {
        List<T> r = new ArrayList<>(v);
        r.sort((a, b) -> ORDEM.compare(chave.apply(a), chave.apply(b)));
        return r;
    }

    public static <T> List<T> ordenar(List<T> v) {
        v.sort(ORDEM::compare);
        return v;
    }

    public static <T> List<T> ordenar(List<T> v, BiFunction<? super T, ? super T, ? extends Number> c) {
        if (c == null) {
            return ordenar(v);
        }
        v.sort((a, b) -> Long.signum(c.apply(a, b).longValue()));
        return v;
    }

    public static <T, U> List<U> mapear(Collection<T> v, Function<? super T, ? extends U> f) {
        List<U> r = new ArrayList<>();
        for (T x : v) {
            r.add(f.apply(x));
        }
        return r;
    }

    public static List<Long> mapear(Intervalo v, Function<Long, Long> f) {
        return mapear(v.paraVetor(), f);
    }

    public static <T> List<T> filtrar(Collection<T> v, Function<? super T, Boolean> f) {
        List<T> r = new ArrayList<>();
        for (T x : v) {
            if (f.apply(x)) {
                r.add(x);
            }
        }
        return r;
    }

    public static <T> List<T> filtrarPor(Collection<T> v, Function<? super T, Boolean> f) {
        return filtrar(v, f);
    }

    public static <T, U> U reduzir(Collection<T> v, BiFunction<U, ? super T, U> f, U inicial) {
        U a = inicial;
        for (T x : v) {
            a = f.apply(a, x);
        }
        return a;
    }

    public static <T> boolean algum(Collection<T> v, Function<? super T, Boolean> f) {
        for (T x : v) {
            if (f.apply(x)) {
                return true;
            }
        }
        return false;
    }

    public static <T> boolean todos(Collection<T> v, Function<? super T, Boolean> f) {
        for (T x : v) {
            if (!f.apply(x)) {
                return false;
            }
        }
        return true;
    }

    public static <T> boolean todosEmCondição(Collection<T> v, Function<? super T, Boolean> f) {
        return todos(v, f);
    }

    public static <T> T encontrar(Collection<T> v, Function<? super T, Boolean> f) {
        for (T x : v) {
            if (f.apply(x)) {
                return x;
            }
        }
        return null;
    }

    public static <T> T primeiroEmCondição(Collection<T> v, Function<? super T, Boolean> f) {
        return encontrar(v, f);
    }

    public static <T> Long encontrarÍndice(List<T> v, Function<? super T, Boolean> f) {
        for (int i = 0; i < v.size(); i++) {
            if (f.apply(v.get(i))) {
                return (long) i;
            }
        }
        return null;
    }

    public static <T> T encontrarÚltimo(List<T> v, Function<? super T, Boolean> f) {
        for (int i = v.size() - 1; i >= 0; i--) {
            if (f.apply(v.get(i))) {
                return v.get(i);
            }
        }
        return null;
    }

    public static <T> Long encontrarÚltimoÍndice(List<T> v, Function<? super T, Boolean> f) {
        for (int i = v.size() - 1; i >= 0; i--) {
            if (f.apply(v.get(i))) {
                return (long) i;
            }
        }
        return null;
    }

    public static <T> void paraCada(Iterable<T> v, Consumer<? super T> f) {
        for (T x : v) {
            f.accept(x);
        }
    }

    public static <T> List<T> inverter(List<T> v) {
        return invertido(v);
    }

    public static <T> boolean incluído(Collection<T> v, T item) {
        for (T x : v) {
            if (igual(x, item)) {
                return true;
            }
        }
        return false;
    }

    public static boolean mesmo(Object a, Object b) {
        return a == b || (a instanceof Number || a instanceof String || a instanceof Character || a instanceof Boolean) && igual(a, b);
    }

    // aleatório
    public static long aleatório_inteiro(long min, long max) {
        return min + (long) Math.floor(sorteio.nextDouble() * (max - min + 1));
    }

    public static double aleatório_real() {
        return sorteio.nextDouble();
    }

    public static <T> T aleatório_escolher(List<T> v) {
        if (v.isEmpty()) {
            throw new ErroDeÍndice("escolher de um vetor vazio");
        }
        return v.get((int) aleatório_inteiro(0, v.size() - 1));
    }

    public static void aleatório_semente(long s) {
        sorteio = new Random(s);
    }

    public static <T> void aleatório_embaralhar(List<T> v) {
        Collections.shuffle(v, sorteio);
    }

    public static <T> List<T> aleatório_amostra(List<T> v, long k) {
        List<T> c = new ArrayList<>(v);
        Collections.shuffle(c, sorteio);
        return new ArrayList<>(c.subList(0, (int) Math.min(k, c.size())));
    }

    public static long aleatórioEntre(long min, long max) {
        return aleatório_inteiro(min, max);
    }

    // matemática
    public static double matemática_log(double x) {
        return Math.log(x);
    }

    public static double matemática_log2(double x) {
        return Math.log(x) / Math.log(2);
    }

    public static long matemática_piso(double x) {
        return (long) Math.floor(x);
    }

    public static long matemática_teto(double x) {
        return (long) Math.ceil(x);
    }

    public static double matemática_arredondar(double x) {
        return arredondar(x);
    }

    public static double matemática_arredondar(double x, Long casas) {
        return casas == null ? arredondar(x) : arredondar(x, casas);
    }

    public static double arredondar(double x, Long casas) {
        return casas == null ? arredondar(x) : arredondar(x, (long) casas);
    }

    public static double matemática_radianos(double g) {
        return Math.toRadians(g);
    }

    public static double matemática_graus(double r) {
        return Math.toDegrees(r);
    }

    public static long matemática_mdc(long a, long b) {
        a = Math.abs(a);
        b = Math.abs(b);
        while (b != 0) {
            long t = a % b;
            a = b;
            b = t;
        }
        return a;
    }

    public static long matemática_mmc(long a, long b) {
        if (a == 0 || b == 0) {
            return 0;
        }
        return Math.abs(a / matemática_mdc(a, b) * b);
    }

    public static long matemática_fatorial(long n) {
        if (n < 0) {
            throw new ErroDeValor("fatorial de número negativo");
        }
        long r = 1;
        for (long i = 2; i <= n; i++) {
            r = Math.multiplyExact(r, i);
        }
        return r;
    }

    public static long matemática_combinação(long n, long k) {
        if (n < 0 || k < 0) {
            throw new ErroDeValor("combinação(" + n + ", " + k + "): os números não podem ser negativos");
        }
        if (k > n) {
            return 0;
        }
        k = Math.min(k, n - k);
        long r = 1;
        for (long i = 0; i < k; i++) {
            long d = i + 1;
            long g = mdcPositivo(r, d);
            r = Math.multiplyExact(r / g, (n - i) / (d / g));
        }
        return r;
    }

    private static long mdcPositivo(long a, long b) {
        while (b != 0) {
            long t = a % b;
            a = b;
            b = t;
        }
        return Math.abs(a);
    }

    public static long matemática_arranjo(long n, long k) {
        if (n < 0 || k < 0) {
            throw new ErroDeValor("arranjo(" + n + ", " + k + "): os números não podem ser negativos");
        }
        if (k > n) {
            return 0;
        }
        long r = 1;
        for (long i = 0; i < k; i++) {
            r = Math.multiplyExact(r, n - i);
        }
        return r;
    }

    public static long matemática_permutação(long n) {
        return matemática_arranjo(n, n);
    }

    public static <T> List<List<T>> matemática_combinações(List<T> v, long k) {
        List<List<T>> r = new ArrayList<>();
        combinar(v, (int) k, 0, new ArrayList<>(), r);
        return r;
    }

    private static <T> void combinar(List<T> v, int k, int de, List<T> atual, List<List<T>> r) {
        if (atual.size() == k) {
            r.add(new ArrayList<>(atual));
            return;
        }
        for (int i = de; i < v.size(); i++) {
            atual.add(v.get(i));
            combinar(v, k, i + 1, atual, r);
            atual.remove(atual.size() - 1);
        }
    }

    public static <T> List<List<T>> matemática_permutações(List<T> v) {
        List<List<T>> r = new ArrayList<>();
        permutar(v, new ArrayList<>(), new boolean[v.size()], r);
        return r;
    }

    private static <T> void permutar(List<T> v, List<T> atual, boolean[] usado, List<List<T>> r) {
        if (atual.size() == v.size()) {
            r.add(new ArrayList<>(atual));
            return;
        }
        for (int i = 0; i < v.size(); i++) {
            if (!usado[i]) {
                usado[i] = true;
                atual.add(v.get(i));
                permutar(v, atual, usado, r);
                atual.remove(atual.size() - 1);
                usado[i] = false;
            }
        }
    }

    public static long matemática_fibonacci(long n) {
        long a = 0;
        long b = 1;
        for (long i = 0; i < n; i++) {
            long t = a + b;
            a = b;
            b = t;
        }
        return a;
    }

    public static boolean matemática_éPrimo(long n) {
        if (n < 2) {
            return false;
        }
        for (long d = 2; d * d <= n; d++) {
            if (n % d == 0) {
                return false;
            }
        }
        return true;
    }

    public static List<Long> matemática_primos(long limite) {
        List<Long> r = new ArrayList<>();
        for (long i = 2; i <= limite; i++) {
            if (matemática_éPrimo(i)) {
                r.add(i);
            }
        }
        return r;
    }

    public static List<Double> matemática_bhaskara(double a, double b, double c) {
        if (a == 0.0) {
            throw new ErroDeValor("bhaskara com a = 0: a equação não é do segundo grau");
        }
        double d = b * b - 4.0 * a * c;
        List<Double> r = new ArrayList<>();
        if (d < 0.0) {
            return r;
        }
        if (d == 0.0) {
            r.add(-b / (2.0 * a) + 0.0);
            return r;
        }
        double s = Math.sqrt(d);
        double x1 = (-b - s) / (2.0 * a);
        double x2 = (-b + s) / (2.0 * a);
        r.add(x1);
        r.add(x2);
        r.sort(Double::compare);
        return r;
    }

    public static double matemática_hipotenusa(double a, double b) {
        return Math.hypot(a, b);
    }

    private static double num(Object x) {
        return ((Number) x).doubleValue();
    }

    public static double matemática_distância(List<?> p, List<?> q) {
        double s = 0;
        for (int i = 0; i < p.size(); i++) {
            double d = num(p.get(i)) - num(q.get(i));
            s += d * d;
        }
        return Math.sqrt(s);
    }

    public static List<Double> matemática_pontoMédio(List<?> p, List<?> q) {
        List<Double> r = new ArrayList<>();
        for (int i = 0; i < p.size(); i++) {
            r.add((num(p.get(i)) + num(q.get(i))) / 2);
        }
        return r;
    }

    public static double matemática_inclinação(List<?> p, List<?> q) {
        return (num(q.get(1)) - num(p.get(1))) / (num(q.get(0)) - num(p.get(0)));
    }

    public static double matemática_áreaPolígono(List<? extends List<?>> v) {
        double s = 0;
        int n = v.size();
        for (int i = 0; i < n; i++) {
            List<?> a = v.get(i);
            List<?> b = v.get((i + 1) % n);
            s += num(a.get(0)) * num(b.get(1)) - num(b.get(0)) * num(a.get(1));
        }
        return Math.abs(s) / 2;
    }

    public static double matemática_produtoEscalar(List<?> u, List<?> v) {
        double s = 0;
        for (int i = 0; i < u.size(); i++) {
            s += num(u.get(i)) * num(v.get(i));
        }
        return s;
    }

    public static List<Double> matemática_produtoVetorial(List<?> u, List<?> v) {
        double a1 = num(u.get(0)), a2 = num(u.get(1)), a3 = num(u.get(2));
        double b1 = num(v.get(0)), b2 = num(v.get(1)), b3 = num(v.get(2));
        return new ArrayList<>(List.of(a2 * b3 - a3 * b2, a3 * b1 - a1 * b3, a1 * b2 - a2 * b1));
    }

    public static double matemática_norma(List<?> v) {
        return Math.sqrt(matemática_produtoEscalar(v, v));
    }

    public static List<Double> matemática_normalizar(List<?> v) {
        double n = matemática_norma(v);
        List<Double> r = new ArrayList<>();
        for (Object x : v) {
            r.add(num(x) / n);
        }
        return r;
    }

    public static List<Double> matemática_somarVetores(List<?> u, List<?> v) {
        List<Double> r = new ArrayList<>();
        for (int i = 0; i < u.size(); i++) {
            r.add(num(u.get(i)) + num(v.get(i)));
        }
        return r;
    }

    public static List<Double> matemática_subtrairVetores(List<?> u, List<?> v) {
        List<Double> r = new ArrayList<>();
        for (int i = 0; i < u.size(); i++) {
            r.add(num(u.get(i)) - num(v.get(i)));
        }
        return r;
    }

    public static List<Double> matemática_multiplicarVetor(List<?> v, double k) {
        List<Double> r = new ArrayList<>();
        for (Object x : v) {
            r.add(num(x) * k);
        }
        return r;
    }

    public static double matemática_ânguloEntre(List<?> u, List<?> v) {
        return Math.acos(matemática_produtoEscalar(u, v) / (matemática_norma(u) * matemática_norma(v)));
    }

    private static double[][] matriz(List<? extends List<?>> m) {
        double[][] r = new double[m.size()][];
        for (int i = 0; i < m.size(); i++) {
            r[i] = new double[m.get(i).size()];
            for (int j = 0; j < r[i].length; j++) {
                r[i][j] = num(m.get(i).get(j));
            }
        }
        return r;
    }

    private static List<List<Double>> lista(double[][] m) {
        List<List<Double>> r = new ArrayList<>();
        for (double[] l : m) {
            List<Double> x = new ArrayList<>();
            for (double d : l) {
                x.add(d);
            }
            r.add(x);
        }
        return r;
    }

    public static List<List<Double>> matemática_identidade(long n) {
        double[][] m = new double[(int) n][(int) n];
        for (int i = 0; i < n; i++) {
            m[i][i] = 1;
        }
        return lista(m);
    }

    public static List<List<Double>> matemática_transposta(List<? extends List<?>> a) {
        double[][] m = matriz(a);
        if (m.length == 0) {
            return new ArrayList<>();
        }
        double[][] t = new double[m[0].length][m.length];
        for (int i = 0; i < m.length; i++) {
            for (int j = 0; j < m[0].length; j++) {
                t[j][i] = m[i][j];
            }
        }
        return lista(t);
    }

    public static List<List<Double>> matemática_somarMatrizes(List<? extends List<?>> a, List<? extends List<?>> b) {
        double[][] x = matriz(a);
        double[][] y = matriz(b);
        for (int i = 0; i < x.length; i++) {
            for (int j = 0; j < x[i].length; j++) {
                x[i][j] += y[i][j];
            }
        }
        return lista(x);
    }

    public static List<List<Double>> matemática_multiplicarMatrizes(List<? extends List<?>> a, List<? extends List<?>> b) {
        double[][] x = matriz(a);
        double[][] y = matriz(b);
        if (x.length > 0 && x[0].length != y.length) {
            throw new ErroDeValor("as dimensões das matrizes não permitem multiplicar");
        }
        double[][] r = new double[x.length][y.length == 0 ? 0 : y[0].length];
        for (int i = 0; i < x.length; i++) {
            for (int j = 0; j < r[i].length; j++) {
                for (int k = 0; k < y.length; k++) {
                    r[i][j] += x[i][k] * y[k][j];
                }
            }
        }
        return lista(r);
    }

    private static void quadrada(double[][] m, String oQue) {
        for (double[] l : m) {
            if (l.length != m.length) {
                throw new ErroDeValor(oQue + " só existe para matrizes quadradas (mesmo número de linhas e colunas)");
            }
        }
    }

    /** Tira o "-0" e o ruído de arredondamento perto de inteiros, como o Gandr. */
    private static double limpo(double x) {
        double r = arredondarLonge(x);
        if (Math.abs(x - r) < 1e-9) {
            return r + 0.0;
        }
        return x;
    }

    /** Arredonda com o meio para longe do zero, como o f64::round do Rust. */
    private static double arredondarLonge(double x) {
        if (Double.isNaN(x) || Double.isInfinite(x)) {
            return x;
        }
        double f = Math.floor(x);
        double d = x - f;
        if (d > 0.5 || (d == 0.5 && x > 0)) {
            return f + 1;
        }
        return f;
    }

    /** Eliminação de Gauss com pivoteamento parcial: o determinante e, se pedido, a inversa. */
    private static Object[] gauss(double[][] m, boolean inverter) {
        int n = m.length;
        double[][] a = new double[n][];
        double[][] inv = new double[n][n];
        for (int i = 0; i < n; i++) {
            a[i] = m[i].clone();
            inv[i][i] = 1.0;
        }
        double det = 1.0;
        for (int c = 0; c < n; c++) {
            int p = c;
            for (int x = c + 1; x < n; x++) {
                if (Double.compare(Math.abs(a[x][c]), Math.abs(a[p][c])) >= 0) {
                    p = x;
                }
            }
            if (Math.abs(a[p][c]) < 1e-12) {
                return new Object[] {0.0, null};
            }
            if (p != c) {
                double[] t = a[p];
                a[p] = a[c];
                a[c] = t;
                t = inv[p];
                inv[p] = inv[c];
                inv[c] = t;
                det = -det;
            }
            double piv = a[c][c];
            det *= piv;
            for (int j = 0; j < n; j++) {
                a[c][j] /= piv;
                inv[c][j] /= piv;
            }
            for (int i = 0; i < n; i++) {
                if (i != c) {
                    double f = a[i][c];
                    if (f != 0.0) {
                        for (int j = 0; j < n; j++) {
                            a[i][j] -= f * a[c][j];
                            inv[i][j] -= f * inv[c][j];
                        }
                    }
                }
            }
        }
        if (inverter) {
            for (double[] l : inv) {
                for (int j = 0; j < l.length; j++) {
                    l[j] = limpo(l[j]);
                }
            }
        }
        return new Object[] {limpo(det), inverter ? inv : null};
    }

    public static double matemática_determinante(List<? extends List<?>> a) {
        double[][] m = matriz(a);
        quadrada(m, "o determinante");
        return (Double) gauss(m, false)[0];
    }

    public static List<List<Double>> matemática_inversa(List<? extends List<?>> a) {
        double[][] m = matriz(a);
        quadrada(m, "a inversa");
        Object inv = gauss(m, true)[1];
        if (inv == null) {
            throw new ErroDeValor("a matriz não tem inversa (o determinante é zero)");
        }
        return lista((double[][]) inv);
    }

    // tempo e sistema
    private static final long INICIO = System.nanoTime();

    public static double tempo_agora() {
        return System.currentTimeMillis() / 1000.0;
    }

    public static long tempo_milissegundos() {
        return (System.nanoTime() - INICIO) / 1_000_000;
    }

    public static void tempo_dormir(long ms) {
        try {
            Thread.sleep(ms);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    public static String tempo_data() {
        return java.time.LocalDate.now().toString();
    }

    public static String tempo_hora() {
        return java.time.LocalTime.now().withNano(0).toString();
    }

    public static List<String> ARGUMENTOS = new ArrayList<>();

    public static List<String> sistema_argumentos() {
        return new ArrayList<>(ARGUMENTOS);
    }

    public static void sistema_sair() {
        System.out.flush();
        System.exit(0);
    }

    public static void sistema_sair(long codigo) {
        System.out.flush();
        System.exit((int) codigo);
    }

    public static String sistema_plataforma() {
        String os = System.getProperty("os.name").toLowerCase();
        return os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
    }

    public static void sistema_escreverErro(Object... valores) {
        StringBuilder s = new StringBuilder();
        for (int i = 0; i < valores.length; i++) {
            if (i > 0) {
                s.append(' ');
            }
            s.append(texto(valores[i]));
        }
        // isolado, como no corretor e no editor web, o erro sai junto com a saída
        if (ISOLADO) {
            System.out.println(s);
            return;
        }
        System.out.flush();
        System.err.println(s);
    }

    public static String sistema_variável(String nome) {
        return ISOLADO ? null : System.getenv(nome);
    }

    // texto

    /** O último texto visto: um laço que lê `t[i]` não refaz a contagem de letras a cada volta. */
    private record TextoVisto(String texto, boolean simples, List<String> grafemas) {
    }

    private static volatile TextoVisto visto = new TextoVisto("", true, List.of());

    /** Verdadeiro quando cada unidade UTF-16 do texto é uma letra inteira (sem acento solto, emoji nem `\r\n`). */
    private static boolean simples(String t) {
        TextoVisto v = visto;
        if (v.texto() == t) {
            return v.simples();
        }
        boolean s = true;
        for (int i = 0; i < t.length() && s; i++) {
            char c = t.charAt(i);
            s = c < 0x300 && c != '\r';
        }
        visto = new TextoVisto(t, s, null);
        return s;
    }

    /** As letras do texto, como o aluno conta (grafemas). A lista volta só para leitura. */
    private static List<String> graf(String t) {
        TextoVisto v = visto;
        if (v.texto() == t && v.grafemas() != null) {
            return v.grafemas();
        }
        List<String> r = new ArrayList<>();
        java.text.BreakIterator b = java.text.BreakIterator.getCharacterInstance();
        b.setText(t);
        int a = b.first();
        for (int z = b.next(); z != java.text.BreakIterator.DONE; a = z, z = b.next()) {
            r.add(t.substring(a, z));
        }
        List<String> g = Collections.unmodifiableList(r);
        boolean s = v.texto() == t ? v.simples() : g.size() == t.length();
        visto = new TextoVisto(t, s, g);
        return g;
    }

    /**
     * O `caractere` do Gandr é uma letra inteira; o `char` do Java guarda uma
     * unidade UTF-16. Um emoji ou uma letra com acento separado não cabe nele.
     */
    private static char umChar(String g) {
        if (g.length() == 1) {
            return g.charAt(0);
        }
        throw new ErroDeValor("a letra \"" + g + "\" não cabe num char do Java; use grafemas() para ter cada letra como texto");
    }

    public static long texto_tamanho(String t) {
        return simples(t) ? t.length() : graf(t).size();
    }

    public static boolean texto_vazio(String t) {
        return t.isEmpty();
    }

    public static String texto_maiúsculo(String t) {
        return t.toUpperCase();
    }

    public static String texto_minúsculo(String t) {
        return t.toLowerCase();
    }

    public static String texto_tudoMaiúsculo(String t) {
        return t.toUpperCase();
    }

    public static String texto_tudoMinúsculo(String t) {
        return t.toLowerCase();
    }

    public static String texto_aparar(String t) {
        return t.strip();
    }

    public static String texto_apararInício(String t) {
        return t.stripLeading();
    }

    public static String texto_apararFim(String t) {
        return t.stripTrailing();
    }

    public static List<String> texto_dividir(String t) {
        List<String> r = new ArrayList<>();
        for (String x : t.strip().split("\\s+")) {
            if (!x.isEmpty()) {
                r.add(x);
            }
        }
        return r;
    }

    public static List<String> texto_dividir(String t, Object sep) {
        if (sep == null) {
            return texto_dividir(t);
        }
        if (sep instanceof Regex r) {
            return regex_dividir(r, t);
        }
        String s = (String) sep;
        if (s.isEmpty()) {
            return graf(t);
        }
        List<String> r = new ArrayList<>();
        int de = 0;
        while (true) {
            int i = t.indexOf(s, de);
            if (i < 0) {
                r.add(t.substring(de));
                return r;
            }
            r.add(t.substring(de, i));
            de = i + s.length();
        }
    }

    public static boolean texto_inclui(String t, String parte) {
        return t.contains(parte);
    }

    public static boolean texto_contém(String t, String parte) {
        return t.contains(parte);
    }

    public static boolean texto_começaCom(String t, String p) {
        return t.startsWith(p);
    }

    public static boolean texto_terminaCom(String t, String p) {
        return t.endsWith(p);
    }

    public static String texto_substituir(String t, String antigo, String novo) {
        return t.replace(antigo, novo);
    }

    public static String texto_substituirTodos(String t, Object expressao, Function<Object, Object> novo) {
        return texto_substituirTodos(t, expressao, (Object) novo);
    }

    public static String texto_substituirTodos(String t, Object expressao, Object novo) {
        if (expressao instanceof Regex r) {
            return regex_substituirTodos(r, t, novo);
        }
        String e = (String) expressao;
        if (e.isEmpty()) {
            throw new ErroDeValor("substituirTodos: o texto a procurar está vazio");
        }
        if (novo instanceof String s) {
            return t.replace(e, s);
        }
        @SuppressWarnings("unchecked")
        Function<Object, Object> f = (Function<Object, Object>) novo;
        return t.replace(e, texto(f.apply(e)));
    }

    public static String texto_fatiar(String t, long inicio) {
        return texto_fatiar(t, inicio, null);
    }

    public static String texto_fatiar(String t, long inicio, Long fim) {
        return fatia(t, inicio, fim);
    }

    public static String texto_subtexto(String t, long inicio) {
        return texto_fatiar(t, inicio, null);
    }

    public static String texto_subtexto(String t, long inicio, Long fim) {
        return texto_fatiar(t, inicio, fim);
    }

    public static List<Character> texto_caracteres(String t) {
        return caracteres(t);
    }

    public static List<String> texto_grafemas(String t) {
        return new ArrayList<>(graf(t));
    }

    public static String texto_repetir(String t, long n) {
        return n <= 0 ? "" : t.repeat((int) n);
    }

    public static String texto_inverter(String t) {
        List<String> g = new ArrayList<>(graf(t));
        Collections.reverse(g);
        return String.join("", g);
    }

    public static Long texto_encontrar(String t, String parte) {
        int i = t.indexOf(parte);
        return i < 0 ? null : (long) graf(t.substring(0, i)).size();
    }

    public static Long texto_encontrarÚltimo(String t, String parte) {
        int i = t.lastIndexOf(parte);
        return i < 0 ? null : (long) graf(t.substring(0, i)).size();
    }

    public static long texto_contar(String t, String parte) {
        return contar(t, parte);
    }

    public static List<String> texto_linhas(String t) {
        List<String> r = new ArrayList<>(Arrays.asList(t.split("\r\n|\n|\r", -1)));
        if (!r.isEmpty() && r.get(r.size() - 1).isEmpty()) {
            r.remove(r.size() - 1);
        }
        return r;
    }

    public static boolean texto_éNúmero(String t) {
        return lerReal(t) != null;
    }

    public static String texto_semAcentos(String t) {
        return Normalizer.normalize(t, Normalizer.Form.NFD).replaceAll("\\p{M}", "");
    }

    public static long texto_comparar(String a, String b) {
        return Integer.signum(a.compareTo(b));
    }

    public static String texto_concatenar(String t, Object... partes) {
        StringBuilder s = new StringBuilder(t);
        for (Object x : partes) {
            s.append(texto(x));
        }
        return s.toString();
    }

    public static Tupla3<String, String, String> texto_partição(String t, String sep) {
        int i = t.indexOf(sep);
        if (i < 0) {
            return new Tupla3<>(t, "", "");
        }
        return new Tupla3<>(t.substring(0, i), sep, t.substring(i + sep.length()));
    }

    public static String texto_centralizar(String t, long largura) {
        return texto_centralizar(t, largura, null);
    }

    public static String texto_centralizar(String t, long largura, String p) {
        String c = p(p, " ");
        int n = t.length();
        if (largura <= n) {
            return t;
        }
        long total = largura - n;
        long esq = total / 2 + (total % 2 == 1 && n % 2 == 1 ? 1 : 0);
        long dir = total - esq;
        return c.repeat((int) esq) + t + c.repeat((int) dir);
    }

    public static String texto_preencherEsquerda(String t, long largura) {
        return texto_preencherEsquerda(t, largura, null);
    }

    public static String texto_preencherEsquerda(String t, long largura, String p) {
        String c = p(p, " ");
        while (t.length() < largura) {
            t = c + t;
        }
        return t;
    }

    public static String texto_preencherDireita(String t, long largura) {
        return texto_preencherDireita(t, largura, null);
    }

    public static String texto_preencherDireita(String t, long largura, String p) {
        String c = p(p, " ");
        while (t.length() < largura) {
            t = t + c;
        }
        return t;
    }

    public static boolean texto_éLetra(String t) {
        return !t.isEmpty() && t.codePoints().allMatch(Character::isLetter);
    }

    public static boolean texto_éDígito(String t) {
        return !t.isEmpty() && t.chars().allMatch(c -> c >= '0' && c <= '9');
    }

    public static boolean texto_éEspaço(String t) {
        return !t.isEmpty() && t.chars().allMatch(Character::isWhitespace);
    }

    public static List<Long> texto_bytes(String t) {
        List<Long> r = new ArrayList<>();
        for (byte b : t.getBytes(StandardCharsets.UTF_8)) {
            r.add((long) (b & 0xff));
        }
        return r;
    }

    public static List<Character> texto_escalares(String t) {
        List<Character> r = new ArrayList<>();
        t.codePoints().forEach(c -> r.add(umChar(new String(Character.toChars(c)))));
        return r;
    }

    /** `{:>8.2}`, `{:05}`, `{:^10}`: alinhamento, largura, zeros e casas. */
    private static String aplicarEspec(Object v, String espec) {
        String e = espec.trim();
        char alinhar = 0;
        if (!e.isEmpty() && "<>^".indexOf(e.charAt(0)) >= 0) {
            alinhar = e.charAt(0);
            e = e.substring(1);
        }
        int ponto = e.indexOf('.');
        String larg = ponto >= 0 ? e.substring(0, ponto) : e;
        String casas = ponto >= 0 ? e.substring(ponto + 1) : null;
        boolean numero = v instanceof Number;
        boolean zeros = alinhar == 0 && larg.length() > 1 && larg.startsWith("0");
        int largura = larg.isEmpty() ? 0 : Integer.parseInt(larg);
        String s;
        if (casas != null) {
            if (!numero) {
                throw new ErroDeTipo("formatar: casas decimais só valem para números");
            }
            s = casas(((Number) v).doubleValue(), Math.min(20, Long.parseLong(casas)));
        } else {
            s = texto(v);
        }
        int n = (int) texto_tamanho(s);
        if (largura > n && zeros && numero) {
            String sinal = s.startsWith("-") ? "-" : "";
            s = sinal + "0".repeat(largura - n) + s.substring(sinal.length());
        } else if (largura > n) {
            int falta = largura - n;
            char a = alinhar != 0 ? alinhar : (numero ? '>' : '<');
            if (a == '>') {
                s = " ".repeat(falta) + s;
            } else if (a == '^') {
                s = " ".repeat(falta / 2) + s + " ".repeat(falta - falta / 2);
            } else {
                s = s + " ".repeat(falta);
            }
        }
        return s;
    }

    public static String texto_formatar(String modelo, Object... valores) {
        StringBuilder s = new StringBuilder();
        int k = 0;
        for (int i = 0; i < modelo.length(); i++) {
            char c = modelo.charAt(i);
            if (c == '{' && i + 1 < modelo.length() && modelo.charAt(i + 1) == '{') {
                s.append('{');
                i++;
            } else if (c == '}' && i + 1 < modelo.length() && modelo.charAt(i + 1) == '}') {
                s.append('}');
                i++;
            } else if (c == '{') {
                int f = modelo.indexOf('}', i);
                String dentro = modelo.substring(i + 1, f);
                Object v;
                String spec = "";
                int dp = dentro.indexOf(':');
                String idx = dp >= 0 ? dentro.substring(0, dp) : dentro;
                if (dp >= 0) {
                    spec = dentro.substring(dp + 1);
                }
                v = idx.isEmpty() ? valores[k++] : valores[Integer.parseInt(idx)];
                s.append(dp >= 0 ? aplicarEspec(v, spec) : texto(v));
                i = f;
            } else {
                s.append(c);
            }
        }
        return s.toString();
    }

    public static boolean texto_corresponde(String t, Object e) {
        return regex_corresponde(comoRegex(e), t);
    }

    public static Correspondência texto_buscar(String t, Object e) {
        return regex_buscar(comoRegex(e), t);
    }

    public static List<String> texto_buscarTodos(String t, Object e) {
        List<String> r = new ArrayList<>();
        for (Correspondência c : regex_buscarTodos(comoRegex(e), t)) {
            r.add(c.texto);
        }
        return r;
    }

    // caractere
    public static boolean caractere_éLetra(char c) {
        return Character.isLetter(c);
    }

    public static boolean caractere_éDígito(char c) {
        return c >= '0' && c <= '9';
    }

    public static boolean caractere_éEspaço(char c) {
        return Character.isWhitespace(c);
    }

    public static char caractere_maiúsculo(char c) {
        return Character.toUpperCase(c);
    }

    public static char caractere_minúsculo(char c) {
        return Character.toLowerCase(c);
    }

    public static long caractere_código(char c) {
        return c;
    }

    public static long caractere_comparar(char a, char b) {
        return Integer.signum(Character.compare(a, b));
    }

    // inteiro
    public static long inteiro_comparar(long a, long b) {
        return Long.compare(a, b);
    }

    public static boolean inteiro_éPar(long n) {
        return n % 2 == 0;
    }

    public static boolean inteiro_éÍmpar(long n) {
        return n % 2 != 0;
    }

    public static boolean inteiro_éPrimo(long n) {
        return matemática_éPrimo(n);
    }

    public static long inteiro_absoluto(long n) {
        return Math.abs(n);
    }

    public static String inteiro_paraBinário(long n) {
        return n < 0 ? "-" + Long.toUnsignedString(-n, 2) : Long.toBinaryString(n);
    }

    public static String inteiro_paraHexadecimal(long n) {
        String s = n < 0 ? "-" + Long.toUnsignedString(-n, 16) : Long.toHexString(n);
        return s.toUpperCase(Locale.ROOT);
    }

    /** Um real escrito em outra base, com a parte fracionária (até 52 dígitos). */
    private static String realNaBase(double x, int base) {
        if (!Double.isFinite(x)) {
            return texto(x);
        }
        boolean neg = x < 0;
        double a = Math.abs(x);
        double inteira = Math.floor(a);
        double frac = a - inteira;
        if (inteira >= 1.8e19) {
            return texto(x);
        }
        StringBuilder s = new StringBuilder(new BigDecimal(inteira).toBigInteger().toString(base).toUpperCase(Locale.ROOT));
        if (frac > 0) {
            s.append('.');
            int casas = 0;
            while (frac > 0 && casas < 52) {
                frac *= base;
                int d = (int) Math.floor(frac);
                s.append(Character.toUpperCase(Character.forDigit(d, base)));
                frac -= d;
                casas++;
            }
        }
        if (neg) {
            s.insert(0, '-');
        }
        return s.toString();
    }

    public static String inteiro_formatar(long n) {
        return Long.toString(n);
    }

    public static String inteiro_formatar(long n, Long casas) {
        return casas == null ? Long.toString(n) : casas((double) n, casas);
    }

    public static double inteiro_raiz(long n) {
        return raiz(n);
    }

    public static long inteiro_potência(long b, long e) {
        return potencia(b, e);
    }

    public static long inteiro_mdc(long a, long b) {
        return matemática_mdc(a, b);
    }

    public static long inteiro_mmc(long a, long b) {
        return matemática_mmc(a, b);
    }

    public static long inteiro_limitar(long n, long min, long max) {
        return Math.max(min, Math.min(max, n));
    }

    public static long inteiro_arredondar(long n) {
        return n;
    }

    public static long inteiro_arredondar(long n, Long casas) {
        if (casas == null || casas >= 0) {
            return n;
        }
        long f = potencia(10, -casas);
        return Math.round((double) n / f) * f;
    }

    public static long inteiro_arredondarParaBaixo(long n) {
        return n;
    }

    public static long inteiro_arredondarParaCima(long n) {
        return n;
    }

    public static long inteiro_truncar(long n) {
        return n;
    }

    public static boolean inteiro_éFinito(long n) {
        return true;
    }

    public static boolean inteiro_éNaN(long n) {
        return false;
    }

    // real
    public static long real_comparar(double a, double b) {
        return Double.compare(a, b);
    }

    public static double real_arredondar(double x) {
        return arredondar(x);
    }

    public static double real_arredondar(double x, Long casas) {
        return arredondar(x, casas);
    }

    public static long real_arredondarParaBaixo(double x) {
        return (long) Math.floor(x);
    }

    public static long real_arredondarParaCima(double x) {
        return (long) Math.ceil(x);
    }

    public static long real_truncar(double x) {
        return (long) x;
    }

    public static double real_absoluto(double x) {
        return Math.abs(x);
    }

    public static String real_formatar(double x) {
        return texto(x);
    }

    public static String real_formatar(double x, Long casas) {
        return casas == null ? texto(x) : casas(x, casas);
    }

    public static double real_raiz(double x) {
        return raiz(x);
    }

    public static double real_potência(double b, double e) {
        return Math.pow(b, e);
    }

    public static boolean real_éFinito(double x) {
        return Double.isFinite(x);
    }

    public static boolean real_éNaN(double x) {
        return Double.isNaN(x);
    }

    public static double real_limitar(double x, double min, double max) {
        return Math.max(min, Math.min(max, x));
    }

    public static String real_paraBinário(double x) {
        return realNaBase(x, 2);
    }

    public static String real_paraHexadecimal(double x) {
        return realNaBase(x, 16);
    }

    // vetor
    public static long vetor_tamanho(List<?> v) {
        return v.size();
    }

    public static boolean vetor_vazio(List<?> v) {
        return v.isEmpty();
    }

    @SafeVarargs
    public static <T> List<T> vetor_adicionar(List<T> v, T... itens) {
        // `adicionar(nulo)` chega aqui como um vetor nulo, não como um item nulo
        if (itens == null) {
            v.add(null);
            return v;
        }
        v.addAll(Arrays.asList(itens));
        return v;
    }

    @SafeVarargs
    public static <T> List<T> vetor_empilhar(List<T> v, T... itens) {
        return vetor_adicionar(v, itens);
    }

    public static <T> void vetor_inserir(List<T> v, long pos, T item) {
        int n = v.size();
        long p = pos < 0 ? Math.max(0, n + pos) : Math.min(pos, n);
        v.add((int) p, item);
    }

    private static ErroDeÍndice fora(long i, int n, String oque) {
        String faixa = n == 0 ? "o " + oque + " está vazio"
                : "o " + oque + " tem " + n + " elemento" + (n == 1 ? "" : "s") + " (posições 0 a " + (n - 1) + ")";
        return new ErroDeÍndice("posição " + i + " fora dos limites: " + faixa);
    }

    public static <T> T vetor_remover(List<T> v, long pos) {
        int n = v.size();
        if (pos < -n || pos >= n) {
            throw fora(pos, n, "vetor");
        }
        return v.remove((int) (pos < 0 ? n + pos : pos));
    }

    public static <T> T vetor_removerÚltimo(List<T> v) {
        if (v.isEmpty()) {
            throw new ErroDeÍndice("removerÚltimo de um vetor vazio");
        }
        return v.remove(v.size() - 1);
    }

    public static <T> T vetor_removerPrimeiro(List<T> v) {
        if (v.isEmpty()) {
            throw new ErroDeÍndice("removerPrimeiro de um vetor vazio");
        }
        return v.remove(0);
    }

    public static <T> boolean vetor_inclui(List<T> v, Object item) {
        for (T x : v) {
            if (igual(x, item)) {
                return true;
            }
        }
        return false;
    }

    public static <T> boolean vetor_contém(List<T> v, Object item) {
        return vetor_inclui(v, item);
    }

    public static <T> Long vetor_índice(List<T> v, Object item) {
        for (int i = 0; i < v.size(); i++) {
            if (igual(v.get(i), item)) {
                return (long) i;
            }
        }
        return null;
    }

    public static <T> long vetor_contar(List<T> v, Object item) {
        long n = 0;
        for (T x : v) {
            if (igual(x, item)) {
                n++;
            }
        }
        return n;
    }

    public static <T> List<T> vetor_inverter(List<T> v) {
        return invertido(v);
    }

    public static <T> void vetor_ordenar(List<T> v) {
        ordenar(v);
    }

    public static <T> void vetor_ordenar(List<T> v, BiFunction<? super T, ? super T, ? extends Number> c) {
        ordenar(v, c);
    }

    public static <T> void vetor_ordenarPor(List<T> v, Function<? super T, ?> chave) {
        v.sort((a, b) -> ORDEM.compare(chave.apply(a), chave.apply(b)));
    }

    public static String vetor_juntar(Collection<?> v) {
        return vetor_juntar(v, null);
    }

    public static String vetor_juntar(Collection<?> v, String sep) {
        StringBuilder s = new StringBuilder();
        String sp = p(sep, ", ");
        boolean primeiro = true;
        for (Object x : v) {
            if (!primeiro) {
                s.append(sp);
            }
            primeiro = false;
            s.append(texto(x));
        }
        return s.toString();
    }

    public static <T> T vetor_primeiro(List<T> v) {
        if (v.isEmpty()) {
            throw new ErroDeÍndice("primeiro de um vetor vazio");
        }
        return v.get(0);
    }

    public static <T> T vetor_último(List<T> v) {
        if (v.isEmpty()) {
            throw new ErroDeÍndice("último de um vetor vazio");
        }
        return v.get(v.size() - 1);
    }

    public static <T> List<T> vetor_copiar(List<T> v) {
        return new ArrayList<>(v);
    }

    public static <T> void vetor_limpar(List<T> v) {
        v.clear();
    }

    public static <T> List<T> vetor_fatiar(List<T> v, long inicio) {
        return fatia(v, inicio, null);
    }

    public static <T> List<T> vetor_fatiar(List<T> v, long inicio, Long fim) {
        return fatia(v, inicio, fim);
    }

    public static <T, U> List<U> vetor_mapear(List<T> v, Function<? super T, ? extends U> f) {
        return mapear(v, f);
    }

    public static <T> List<T> vetor_filtrar(List<T> v, Function<? super T, Boolean> f) {
        return filtrar(v, f);
    }

    public static <T> List<T> vetor_filtrarPor(List<T> v, Function<? super T, Boolean> f) {
        return filtrar(v, f);
    }

    public static <T, U> U vetor_reduzir(List<T> v, BiFunction<U, ? super T, U> f, U inicial) {
        return reduzir(v, f, inicial);
    }

    public static long vetor_somar(List<Long> v) {
        return somar(v);
    }

    public static double vetor_somarReais(List<Double> v) {
        return somarReais(v);
    }

    public static <T extends Comparable<? super T>> T vetor_máximo(List<T> v) {
        return máximo(v);
    }

    public static <T extends Comparable<? super T>> T vetor_mínimo(List<T> v) {
        return mínimo(v);
    }

    public static double vetor_média(List<Long> v) {
        if (v.isEmpty()) {
            throw new ErroAritmético("média de um vetor vazio");
        }
        return (double) somar(v) / v.size();
    }

    public static double vetor_médiaReais(List<Double> v) {
        if (v.isEmpty()) {
            throw new ErroAritmético("média de um vetor vazio");
        }
        return somarReais(v) / v.size();
    }

    public static <T> List<Tupla2<Long, T>> vetor_enumerar(List<T> v) {
        return enumerar(v);
    }

    public static <T> boolean vetor_algum(List<T> v, Function<? super T, Boolean> f) {
        return algum(v, f);
    }

    public static <T> boolean vetor_todos(List<T> v, Function<? super T, Boolean> f) {
        return todos(v, f);
    }

    public static <T> void vetor_trocar(List<T> v, long i, long j) {
        int a = posicao(v.size(), i);
        int b = posicao(v.size(), j);
        T t = v.get(a);
        v.set(a, v.get(b));
        v.set(b, t);
    }

    @SafeVarargs
    public static <T> List<T> vetor_concatenar(List<T> v, List<? extends T>... outros) {
        List<T> r = new ArrayList<>(v);
        for (List<? extends T> o : outros) {
            r.addAll(o);
        }
        return r;
    }

    public static <T> Tupla vetor_paraTupla(List<T> v) {
        return tupla(v.toArray());
    }

    public static <T> void vetor_embaralhar(List<T> v) {
        Collections.shuffle(v, sorteio);
    }

    public static <T> void vetor_embaralhar(List<T> v, Long semente) {
        Collections.shuffle(v, semente == null ? sorteio : new Random(semente));
    }

    public static <T> Long vetor_buscaBinária(List<T> v, T item) {
        int a = 0;
        int b = v.size() - 1;
        while (a <= b) {
            int m = (a + b) / 2;
            int c = ORDEM.compare(v.get(m), item);
            if (c == 0) {
                return (long) m;
            }
            if (c < 0) {
                a = m + 1;
            } else {
                b = m - 1;
            }
        }
        return null;
    }

    public static <T> List<T> vetor_únicos(List<T> v) {
        List<T> r = new ArrayList<>();
        for (T x : v) {
            if (!vetor_inclui(r, x)) {
                r.add(x);
            }
        }
        return r;
    }

    public static <T, K> Map<K, List<T>> vetor_agrupar(List<T> v, Function<? super T, ? extends K> chave) {
        Map<K, List<T>> d = new LinkedHashMap<>();
        for (T x : v) {
            d.computeIfAbsent(chave.apply(x), k -> new ArrayList<>()).add(x);
        }
        return d;
    }

    public static <T> List<List<T>> vetor_janelas(List<T> v, long n) {
        List<List<T>> r = new ArrayList<>();
        for (int i = 0; i + n <= v.size(); i++) {
            r.add(new ArrayList<>(v.subList(i, (int) (i + n))));
        }
        return r;
    }

    public static <T> List<List<T>> vetor_pedaços(List<T> v, long n) {
        List<List<T>> r = new ArrayList<>();
        for (int i = 0; i < v.size(); i += (int) n) {
            r.add(new ArrayList<>(v.subList(i, (int) Math.min(v.size(), i + n))));
        }
        return r;
    }

    public static <T, U> List<Tupla2<T, U>> vetor_zipar(List<T> v, List<U> o) {
        return zipar(v, o);
    }

    public static <T> T vetor_encontrar(List<T> v, Function<? super T, Boolean> f) {
        return encontrar(v, f);
    }

    public static <T> Long vetor_encontrarÍndice(List<T> v, Function<? super T, Boolean> f) {
        return encontrarÍndice(v, f);
    }

    public static <T> T vetor_encontrarÚltimo(List<T> v, Function<? super T, Boolean> f) {
        return encontrarÚltimo(v, f);
    }

    public static <T> Long vetor_encontrarÚltimoÍndice(List<T> v, Function<? super T, Boolean> f) {
        return encontrarÚltimoÍndice(v, f);
    }

    public static <T> void vetor_paraCada(List<T> v, Consumer<? super T> f) {
        paraCada(v, f);
    }

    @SafeVarargs
    public static <T> List<T> vetor_encaixar(List<T> v, long inicio, long quantidade, T... novos) {
        int n = v.size();
        int a = limite(n, inicio, 0);
        int b = (int) Math.min(n, a + Math.max(0, quantidade));
        List<T> removidos = new ArrayList<>(v.subList(a, b));
        v.subList(a, b).clear();
        v.addAll(a, Arrays.asList(novos));
        return removidos;
    }

    // dicionário
    public static long dicionário_tamanho(Map<?, ?> d) {
        return d.size();
    }

    public static boolean dicionário_vazio(Map<?, ?> d) {
        return d.isEmpty();
    }

    public static <K, V> List<K> dicionário_chaves(Map<K, V> d) {
        return new ArrayList<>(d.keySet());
    }

    public static <K, V> List<V> dicionário_valores(Map<K, V> d) {
        return new ArrayList<>(d.values());
    }

    public static <K, V> List<Tupla2<K, V>> dicionário_itens(Map<K, V> d) {
        return pares(d);
    }

    public static <K, V> boolean dicionário_contém(Map<K, V> d, Object chave) {
        return d.containsKey(chave);
    }

    public static <K, V> V dicionário_obter(Map<K, V> d, Object chave) {
        return d.get(chave);
    }

    public static <K, V> V dicionário_obter(Map<K, V> d, Object chave, V seAusente) {
        return d.containsKey(chave) ? d.get(chave) : seAusente;
    }

    public static <K, V> boolean dicionário_remover(Map<K, V> d, Object chave) {
        if (d.containsKey(chave)) {
            d.remove(chave);
            return true;
        }
        return false;
    }

    public static <K, V> void dicionário_limpar(Map<K, V> d) {
        d.clear();
    }

    public static <K, V> Map<K, V> dicionário_mesclar(Map<K, V> d, Map<? extends K, ? extends V> o) {
        Map<K, V> r = new LinkedHashMap<>(d);
        r.putAll(o);
        return r;
    }

    public static <K, V> Map<K, V> dicionário_concatenar(Map<K, V> d, Map<? extends K, ? extends V> o) {
        return dicionário_mesclar(d, o);
    }

    public static <K, V> V dicionário_definirSeAusente(Map<K, V> d, K chave, V valor) {
        if (!d.containsKey(chave)) {
            d.put(chave, valor);
        }
        return d.get(chave);
    }

    public static <K, V> long dicionário_contar(Map<K, V> d, Object valor) {
        long n = 0;
        for (V x : d.values()) {
            if (igual(x, valor)) {
                n++;
            }
        }
        return n;
    }

    // tupla
    public static long tupla_tamanho(Tupla t) {
        return tamanho(t);
    }

    public static List<Object> tupla_paraVetor(Tupla t) {
        return new ArrayList<>(t.itens());
    }

    public static String tupla_paraTexto(Tupla t) {
        return texto(t);
    }

    @SuppressWarnings({"rawtypes", "unchecked"})
    public static Tupla tupla(Object... v) {
        return switch (v.length) {
            case 2 -> new Tupla2(v[0], v[1]);
            case 3 -> new Tupla3(v[0], v[1], v[2]);
            case 4 -> new Tupla4(v[0], v[1], v[2], v[3]);
            case 5 -> new Tupla5(v[0], v[1], v[2], v[3], v[4]);
            case 6 -> new Tupla6(v[0], v[1], v[2], v[3], v[4], v[5]);
            default -> new TuplaN(v);
        };
    }

    public static Tupla tupla(List<?> v) {
        return tupla(v.toArray());
    }

    // intervalo
    public static List<Long> intervalo_paraVetor(Intervalo i) {
        return i.paraVetor();
    }

    public static long intervalo_tamanho(Intervalo i) {
        return i.tamanho();
    }

    // conjunto
    public static long conjunto_tamanho(Set<?> c) {
        return c.size();
    }

    public static boolean conjunto_vazio(Set<?> c) {
        return c.isEmpty();
    }

    public static <T> void conjunto_adicionar(Set<T> c, T item) {
        c.add(item);
    }

    public static <T> boolean conjunto_remover(Set<T> c, Object item) {
        return c.remove(item);
    }

    public static <T> boolean conjunto_contém(Set<T> c, Object item) {
        return c.contains(item);
    }

    public static <T> Set<T> conjunto_união(Set<T> a, Set<? extends T> b) {
        Set<T> r = new LinkedHashSet<>(a);
        r.addAll(b);
        return r;
    }

    public static <T> Set<T> conjunto_interseção(Set<T> a, Set<?> b) {
        Set<T> r = new LinkedHashSet<>(a);
        r.retainAll(b);
        return r;
    }

    public static <T> Set<T> conjunto_diferença(Set<T> a, Set<?> b) {
        Set<T> r = new LinkedHashSet<>(a);
        r.removeAll(b);
        return r;
    }

    public static <T> Set<T> conjunto_diferençaSimétrica(Set<T> a, Set<T> b) {
        Set<T> r = conjunto_diferença(a, b);
        r.addAll(conjunto_diferença(b, a));
        return r;
    }

    public static <T> boolean conjunto_éSubconjunto(Set<T> a, Set<?> b) {
        return b.containsAll(a);
    }

    public static <T> List<T> conjunto_paraVetor(Set<T> c) {
        return new ArrayList<>(c);
    }

    public static <T> void conjunto_limpar(Set<T> c) {
        c.clear();
    }

    // expressões regulares
    public static Regex regex(String e) {
        return new Regex(e, "");
    }

    public static Regex regex(String e, String opcoes) {
        return new Regex(e, p(opcoes, ""));
    }

    private static Regex comoRegex(Object e) {
        return e instanceof Regex r ? r : new Regex((String) e, "");
    }

    public static boolean regex_corresponde(Regex r, String alvo) {
        return r.p.matcher(alvo).matches();
    }

    public static Correspondência regex_buscar(Regex r, String alvo) {
        java.util.regex.Matcher m = r.p.matcher(alvo);
        return m.find() ? new Correspondência(m, r, alvo) : null;
    }

    public static List<Correspondência> regex_buscarTodos(Regex r, String alvo) {
        List<Correspondência> v = new ArrayList<>();
        java.util.regex.Matcher m = r.p.matcher(alvo);
        while (m.find()) {
            v.add(new Correspondência(m, r, alvo));
        }
        return v;
    }

    @SuppressWarnings("unchecked")
    /** A troca feita por uma função, que recebe cada correspondência. */
    public static String regex_substituirTodos(Regex r, String alvo, Function<Object, Object> novo) {
        return regex_substituirTodos(r, alvo, (Object) novo);
    }

    public static String regex_substituirTodos(Regex r, String alvo, Object novo) {
        java.util.regex.Matcher m = r.p.matcher(alvo);
        StringBuilder s = new StringBuilder();
        while (m.find()) {
            String troca = novo instanceof String t ? expandir(r, m, t)
                    : texto(((Function<Object, Object>) novo).apply(m.group()));
            m.appendReplacement(s, java.util.regex.Matcher.quoteReplacement(troca));
        }
        m.appendTail(s);
        return s.toString();
    }

    /** O modelo da troca com `$0`, `$1`, `${nome}` e `$<nome>` no lugar dos grupos; `$$` é um cifrão. */
    private static String expandir(Regex r, java.util.regex.Matcher m, String modelo) {
        StringBuilder s = new StringBuilder();
        int n = m.groupCount();
        int i = 0;
        while (i < modelo.length()) {
            char c = modelo.charAt(i);
            if (c == '$' && i + 1 < modelo.length()) {
                char d = modelo.charAt(i + 1);
                if (d == '$') {
                    s.append('$');
                    i += 2;
                    continue;
                }
                if (d >= '0' && d <= '9') {
                    int j = i + 1;
                    int g = 0;
                    while (j < modelo.length() && Character.isDigit(modelo.charAt(j))
                        && g * 10 + (modelo.charAt(j) - '0') <= n) {
                        g = g * 10 + (modelo.charAt(j) - '0');
                        j++;
                    }
                    if (j == i + 1) throw new ErroDeValor("$" + d + " se refere a um grupo que não existe");
                    String v = m.group(g);
                    s.append(v == null ? "" : v);
                    i = j;
                    continue;
                }
                if (d == '{' || d == '<') {
                    int f = modelo.indexOf(d == '{' ? '}' : '>', i + 2);
                    if (f >= 0) {
                        String nome = modelo.substring(i + 2, f);
                        String v;
                        if (nome.matches("\\d+") && Integer.parseInt(nome) <= n) {
                            v = m.group(Integer.parseInt(nome));
                        } else if (regex_nomes(r).contains(nome)) {
                            v = m.group(nome);
                        } else {
                            throw new ErroDeValor("não existe grupo chamado `" + nome + "` para $" + d + nome
                                + (d == '{' ? '}' : '>'));
                        }
                        s.append(v == null ? "" : v);
                        i = f + 1;
                        continue;
                    }
                }
            }
            s.append(c);
            i++;
        }
        return s.toString();
    }

    public static List<String> regex_dividir(Regex r, String alvo) {
        return new ArrayList<>(Arrays.asList(r.p.split(alvo, -1)));
    }

    public static String regex_padrão(Regex r) {
        return r.padrao;
    }

    public static String regex_opções(Regex r) {
        return r.opcoes;
    }

    public static List<String> regex_nomes(Regex r) {
        List<String> v = new ArrayList<>();
        java.util.regex.Matcher m = java.util.regex.Pattern.compile("\\(\\?<([a-zA-Z][a-zA-Z0-9]*)>").matcher(r.padrao);
        while (m.find()) {
            v.add(m.group(1));
        }
        return v;
    }

    public static String correspondência_texto(Correspondência c) {
        return c.texto;
    }

    public static long correspondência_início(Correspondência c) {
        return c.inicio;
    }

    public static long correspondência_fim(Correspondência c) {
        return c.fim;
    }

    public static String correspondência_grupo(Correspondência c) {
        return c.texto;
    }

    public static String correspondência_grupo(Correspondência c, Object qual) {
        if (qual == null) {
            return c.texto;
        }
        if (qual instanceof Number n) {
            return n.intValue() == 0 ? c.texto : c.grupos.get(n.intValue() - 1);
        }
        return c.nomeados.get((String) qual);
    }

    public static List<String> correspondência_grupos(Correspondência c) {
        return new ArrayList<>(c.grupos);
    }

    public static Map<String, String> correspondência_nomeados(Correspondência c) {
        return new LinkedHashMap<>(c.nomeados);
    }

    // formatos
    public static String formatos_json(Object v) {
        return formatos_json(v, null);
    }

    public static String formatos_json(Object v, Long recuo) {
        StringBuilder s = new StringBuilder();
        json(v, s, recuo == null ? -1 : (int) (long) recuo, 0);
        return s.toString();
    }

    private static void json(Object v, StringBuilder s, int recuo, int nivel) {
        if (v == null) {
            s.append("null");
        } else if (v instanceof String t) {
            s.append('"');
            for (char c : t.toCharArray()) {
                switch (c) {
                    case '"' -> s.append("\\\"");
                    case '\\' -> s.append("\\\\");
                    case '\n' -> s.append("\\n");
                    case '\t' -> s.append("\\t");
                    case '\r' -> s.append("\\r");
                    default -> s.append(c);
                }
            }
            s.append('"');
        } else if (v instanceof Boolean || v instanceof Long || v instanceof Integer || v instanceof BigInteger) {
            s.append(v);
        } else if (v instanceof Double d) {
            s.append(Double.isFinite(d) ? texto((double) d) : "null");
        } else if (v instanceof Character c) {
            json(String.valueOf(c), s, recuo, nivel);
        } else if (v instanceof Enum<?> e) {
            json(e.name(), s, recuo, nivel);
        } else if (v instanceof Record r) {
            // um registro vira um objeto JSON com os campos dele
            Map<String, Object> campos = new LinkedHashMap<>();
            for (RecordComponent c : r.getClass().getRecordComponents()) {
                try {
                    c.getAccessor().setAccessible(true);
                    campos.put(c.getName(), c.getAccessor().invoke(r));
                } catch (ReflectiveOperationException ex) {
                    campos.put(c.getName(), null);
                }
            }
            json(campos, s, recuo, nivel);
        } else if (!(v instanceof Map) && !(v instanceof Collection) && !(v instanceof Tupla)
                && !(v instanceof String) && camposDoObjeto(v) != null) {
            json(camposDoObjeto(v), s, recuo, nivel);
        } else if (v instanceof Map<?, ?> m) {
            if (m.isEmpty()) {
                s.append("{}");
                return;
            }
            s.append('{');
            boolean primeiro = true;
            for (Map.Entry<?, ?> e : m.entrySet()) {
                if (!primeiro) {
                    s.append(recuo < 0 ? ", " : ",");
                }
                primeiro = false;
                if (recuo >= 0) {
                    s.append('\n').append(" ".repeat(recuo * (nivel + 1)));
                }
                json(texto(e.getKey()), s, recuo, nivel + 1);
                s.append(": ");
                json(e.getValue(), s, recuo, nivel + 1);
            }
            if (recuo >= 0) {
                s.append('\n').append(" ".repeat(recuo * nivel));
            }
            s.append('}');
        } else if (v instanceof Collection<?> || v instanceof Tupla) {
            Collection<?> c = v instanceof Tupla t ? tupla_paraVetor(t) : (Collection<?>) v;
            if (c.isEmpty()) {
                s.append("[]");
                return;
            }
            s.append('[');
            boolean primeiro = true;
            for (Object x : c) {
                if (!primeiro) {
                    s.append(recuo < 0 ? ", " : ",");
                }
                primeiro = false;
                if (recuo >= 0) {
                    s.append('\n').append(" ".repeat(recuo * (nivel + 1)));
                }
                json(x, s, recuo, nivel + 1);
            }
            if (recuo >= 0) {
                s.append('\n').append(" ".repeat(recuo * nivel));
            }
            s.append(']');
        } else {
            json(texto(v), s, recuo, nivel);
        }
    }

    /** Os campos de um objeto de uma classe do programa, do pai para o filho; nulo para os da biblioteca. */
    private static Map<String, Object> camposDoObjeto(Object v) {
        Class<?> c = v.getClass();
        if (c.getName().startsWith("java.") || c == Intervalo.class || v instanceof Throwable) {
            return null;
        }
        List<Class<?>> cadeia = new ArrayList<>();
        for (Class<?> k = c; k != null && k != Object.class; k = k.getSuperclass()) {
            cadeia.add(0, k);
        }
        Map<String, Object> r = new LinkedHashMap<>();
        for (Class<?> k : cadeia) {
            for (java.lang.reflect.Field f : k.getDeclaredFields()) {
                if (java.lang.reflect.Modifier.isStatic(f.getModifiers()) || f.isSynthetic()) {
                    continue;
                }
                try {
                    f.setAccessible(true);
                    r.put(f.getName(), f.get(v));
                } catch (ReflectiveOperationException | RuntimeException ex) {
                    r.put(f.getName(), null);
                }
            }
        }
        return r;
    }

    public static Object formatos_lerJson(String t) {
        LeitorJson l = new LeitorJson(t);
        Object v = l.valor(0);
        l.espacos();
        if (l.i < t.length()) {
            throw l.erro("sobrou texto depois do valor" + l.achou());
        }
        return v;
    }

    /** Leitor de JSON com as mesmas mensagens do Gandr. */
    private static final class LeitorJson {
        final String t;
        int i;

        LeitorJson(String t) {
            this.t = t;
        }

        int linha() {
            int n = 1;
            int fim = Math.min(i, t.length());
            for (int k = 0; k < fim; k++) {
                if (t.charAt(k) == '\n') {
                    n++;
                }
            }
            return n;
        }

        Erro erro(String msg) {
            return new Erro("JSON mal formatado na linha " + linha() + ": " + msg, null);
        }

        static boolean espaco(int c) {
            return (c >= 0x09 && c <= 0x0D) || c == 0x20 || c == 0x85 || c == 0xA0 || c == 0x1680
                || (c >= 0x2000 && c <= 0x200A) || c == 0x2028 || c == 0x2029 || c == 0x202F
                || c == 0x205F || c == 0x3000;
        }

        void espacos() {
            while (i < t.length() && espaco(t.charAt(i))) {
                i++;
            }
        }

        String achou() {
            if (i >= t.length()) {
                return ", mas o texto acabou";
            }
            return ", mas achou '" + new String(Character.toChars(t.codePointAt(i))) + "'";
        }

        void espera(char ch) {
            espacos();
            if (i < t.length() && t.charAt(i) == ch) {
                i++;
                return;
            }
            throw erro("esperava '" + ch + "'" + achou());
        }

        boolean em(char ch) {
            return i < t.length() && t.charAt(i) == ch;
        }

        Object valor(int prof) {
            if (prof > 500) {
                throw erro("aninhamento fundo demais");
            }
            espacos();
            if (i >= t.length()) {
                throw erro("esperava um valor, mas o texto acabou");
            }
            char c = t.charAt(i);
            if (c == '{') {
                i++;
                Map<String, Object> m = new LinkedHashMap<>();
                espacos();
                if (em('}')) {
                    i++;
                    return m;
                }
                while (true) {
                    espacos();
                    if (!em('"')) {
                        throw erro("as chaves de um objeto JSON ficam entre aspas" + achou());
                    }
                    String k = texto();
                    espera(':');
                    Object v = valor(prof + 1);
                    m.put(k, v);
                    espacos();
                    if (em(',')) {
                        i++;
                    } else if (em('}')) {
                        i++;
                        return m;
                    } else {
                        throw erro("esperava ',' ou '}'" + achou());
                    }
                }
            }
            if (c == '[') {
                i++;
                List<Object> l = new ArrayList<>();
                espacos();
                if (em(']')) {
                    i++;
                    return l;
                }
                while (true) {
                    l.add(valor(prof + 1));
                    espacos();
                    if (em(',')) {
                        i++;
                    } else if (em(']')) {
                        i++;
                        return l;
                    } else {
                        throw erro("esperava ',' ou ']'" + achou());
                    }
                }
            }
            if (c == '"') {
                return texto();
            }
            if (c == '-' || (c >= '0' && c <= '9')) {
                return numero();
            }
            if (t.startsWith("true", i)) {
                i += 4;
                return true;
            }
            if (t.startsWith("false", i)) {
                i += 5;
                return false;
            }
            if (t.startsWith("null", i)) {
                i += 4;
                return null;
            }
            throw erro("valor inesperado" + achou());
        }

        String texto() {
            i++;
            StringBuilder s = new StringBuilder();
            while (true) {
                if (i >= t.length()) {
                    throw erro("texto sem as aspas de fechamento");
                }
                char c = t.charAt(i);
                if (c == '"') {
                    i++;
                    return s.toString();
                }
                if (c != '\\') {
                    s.append(c);
                    i++;
                    continue;
                }
                i++;
                char e = i < t.length() ? t.charAt(i) : '\0';
                i++;
                switch (e) {
                    case 'n' -> s.append('\n');
                    case 't' -> s.append('\t');
                    case 'r' -> s.append('\r');
                    case 'b' -> s.append('\b');
                    case 'f' -> s.append('\f');
                    case '"', '\\', '/' -> s.append(e);
                    case 'u' -> {
                        int cod = hex4();
                        if (cod >= 0xD800 && cod < 0xDC00 && t.startsWith("\\u", i)) {
                            i += 2;
                            int baixo = hex4();
                            cod = 0x10000 + ((cod - 0xD800) << 10) + ((baixo - 0xDC00) & 0x3FF);
                        }
                        if (cod >= 0xD800 && cod < 0xE000 || cod > 0x10FFFF) {
                            cod = 0xFFFD;
                        }
                        s.appendCodePoint(cod);
                    }
                    default -> throw erro("escape inválido dentro do texto");
                }
            }
        }

        int hex4() {
            if (i + 4 > t.length()) {
                throw erro("\\u precisa de 4 dígitos hexadecimais");
            }
            String h = t.substring(i, i + 4);
            i += 4;
            for (int k = 0; k < 4; k++) {
                if (Character.digit(h.charAt(k), 16) < 0 || h.charAt(k) > 'f') {
                    throw erro("\\u precisa de 4 dígitos hexadecimais");
                }
            }
            return Integer.parseInt(h, 16);
        }

        Object numero() {
            int ini = i;
            while (i < t.length() && "0123456789+-.eE".indexOf(t.charAt(i)) >= 0) {
                i++;
            }
            String s = t.substring(ini, i);
            if (s.indexOf('.') < 0 && s.indexOf('e') < 0 && s.indexOf('E') < 0) {
                try {
                    return Long.parseLong(s);
                } catch (NumberFormatException ex) {
                    // cai para real, como no Gandr
                }
            }
            try {
                double r = Double.parseDouble(s);
                if (Double.isFinite(r)) {
                    return r;
                }
            } catch (NumberFormatException ex) {
                // número inválido
            }
            throw erro("número inválido: " + s);
        }
    }

    public static String formatos_milhares(long n) {
        String s = Long.toString(Math.abs(n));
        StringBuilder r = new StringBuilder();
        for (int i = 0; i < s.length(); i++) {
            if (i > 0 && (s.length() - i) % 3 == 0) {
                r.append('.');
            }
            r.append(s.charAt(i));
        }
        return (n < 0 ? "-" : "") + r;
    }

    public static String formatos_moeda(double v) {
        long centavos = Math.round(Math.abs(v) * 100);
        String r = "R$ " + formatos_milhares(centavos / 100) + "," + String.format("%02d", centavos % 100);
        return v < 0 ? "-" + r : r;
    }

    public static String formatos_porcentagem(double v) {
        return formatos_porcentagem(v, null);
    }

    public static String formatos_porcentagem(double v, Long casas) {
        String s = casas(v * 100, casas == null ? 1 : casas);
        return s.replace('.', ',') + "%";
    }

    // ----- valores do tipo `qualquer` ---------------------------------------------

    private static String nomeDoMembro(String n) {
        return n.endsWith("_") ? n.substring(0, n.length() - 1) : n;
    }

    private static java.lang.reflect.Field campoDaClasse(Class<?> c, String nome) {
        for (Class<?> k = c; k != null && k != Object.class; k = k.getSuperclass()) {
            try {
                return k.getDeclaredField(nome);
            } catch (NoSuchFieldException e) {
                // segue para a classe mãe
            }
        }
        return null;
    }

    private static void conferirAcesso(int mods, Class<?> dona, Class<?> quem, String nome) {
        String n = nomeDoMembro(nome);
        if (java.lang.reflect.Modifier.isPrivate(mods) && dona != quem) {
            throw new Erro("`" + n + "` é privado em `" + dona.getSimpleName() + "`");
        }
        if (java.lang.reflect.Modifier.isProtected(mods) && (quem == null || !dona.isAssignableFrom(quem))) {
            throw new Erro("`" + n + "` é protegido em `" + dona.getSimpleName() + "`");
        }
    }

    private static RuntimeException semMembro(Object alvo, String nome) {
        if (alvo instanceof Nativo n) {
            return new ErroDeTipo(n.tipoGandr() + " não tem o método `" + nomeDoMembro(nome) + "`");
        }
        return new Erro(alvo.getClass().getSimpleName() + " não tem o membro `" + nomeDoMembro(nome) + "`");
    }

    /** `alvo.nome` quando `alvo` é do tipo `qualquer`: confere `privado` e `protegido` na execução. */
    public static Object campo(Object alvo, String nome, Class<?> quem) {
        if (alvo == null) throw new ErroDeNulo("acesso a `" + nomeDoMembro(nome) + "` num valor nulo");
        if (alvo instanceof Map<?, ?> m && m.containsKey(nome)) return m.get(nome);
        java.lang.reflect.Field f = campoDaClasse(alvo.getClass(), nome);
        try {
            if (f != null) {
                conferirAcesso(f.getModifiers(), f.getDeclaringClass(), quem, nome);
                f.setAccessible(true);
                return f.get(alvo);
            }
            String cap = Character.toUpperCase(nome.charAt(0)) + nome.substring(1);
            for (String m : new String[] {nome, "get" + cap}) {
                java.lang.reflect.Method mt = metodoSemArgumentos(alvo.getClass(), m);
                if (mt != null) {
                    conferirAcesso(mt.getModifiers(), mt.getDeclaringClass(), quem, nome);
                    mt.setAccessible(true);
                    return mt.invoke(alvo);
                }
            }
        } catch (IllegalAccessException e) {
            throw new Erro(e.getMessage());
        } catch (java.lang.reflect.InvocationTargetException e) {
            throw relancar(e);
        }
        throw semMembro(alvo, nome);
    }

    private static java.lang.reflect.Method metodoSemArgumentos(Class<?> c, String nome) {
        for (Class<?> k = c; k != null && k != Object.class; k = k.getSuperclass()) {
            for (java.lang.reflect.Method m : k.getDeclaredMethods()) {
                if (m.getName().equals(nome) && m.getParameterCount() == 0) return m;
            }
        }
        return null;
    }

    private static RuntimeException relancar(java.lang.reflect.InvocationTargetException e) {
        Throwable c = e.getCause();
        if (c instanceof RuntimeException r) return r;
        if (c instanceof Error er) throw er;
        return new Erro(String.valueOf(c));
    }

    /** `alvo.nome = valor` quando `alvo` é do tipo `qualquer`. */
    public static void definirCampo(Object alvo, String nome, Object valor, Class<?> quem) {
        if (alvo == null) throw new ErroDeNulo("acesso a `" + nomeDoMembro(nome) + "` num valor nulo");
        java.lang.reflect.Field f = campoDaClasse(alvo.getClass(), nome);
        try {
            if (f != null) {
                conferirAcesso(f.getModifiers(), f.getDeclaringClass(), quem, nome);
                f.setAccessible(true);
                f.set(alvo, converterPara(f.getType(), valor));
                return;
            }
            String cap = Character.toUpperCase(nome.charAt(0)) + nome.substring(1);
            for (Class<?> k = alvo.getClass(); k != null && k != Object.class; k = k.getSuperclass()) {
                for (java.lang.reflect.Method m : k.getDeclaredMethods()) {
                    if (m.getName().equals("set" + cap) && m.getParameterCount() == 1) {
                        conferirAcesso(m.getModifiers(), k, quem, nome);
                        m.setAccessible(true);
                        m.invoke(alvo, converterPara(m.getParameterTypes()[0], valor));
                        return;
                    }
                }
            }
        } catch (IllegalAccessException e) {
            throw new Erro(e.getMessage());
        } catch (java.lang.reflect.InvocationTargetException e) {
            throw relancar(e);
        }
        throw semMembro(alvo, nome);
    }

    /** `alvo.nome(argumentos)` quando `alvo` é do tipo `qualquer`. */
    public static Object chamar(Object alvo, String nome, Class<?> quem, Object... args) {
        if (alvo == null) throw new ErroDeNulo("chamada de `" + nomeDoMembro(nome) + "` num valor nulo");
        java.lang.reflect.Method achado = null;
        for (Class<?> k = alvo.getClass(); k != null && achado == null; k = k.getSuperclass()) {
            for (java.lang.reflect.Method m : k.getDeclaredMethods()) {
                if (m.getName().equals(nome) && aceita(m.getParameterTypes(), m.isVarArgs(), args)) {
                    achado = m;
                    break;
                }
            }
        }
        if (achado == null) {
            for (java.lang.reflect.Method m : alvo.getClass().getMethods()) {
                if (m.getName().equals(nome) && aceita(m.getParameterTypes(), m.isVarArgs(), args)) {
                    achado = m;
                    break;
                }
            }
        }
        if (achado == null) {
            Object f = null;
            try {
                f = campo(alvo, nome, quem);
            } catch (Erro e) {
                // não é um campo com função
            }
            if (f != null) return chamarValor(f, args);
            throw semMembro(alvo, nome);
        }
        conferirAcesso(achado.getModifiers(), achado.getDeclaringClass(), quem, nome);
        try {
            achado.setAccessible(true);
            return achado.invoke(alvo, ajustar(achado.getParameterTypes(), achado.isVarArgs(), args));
        } catch (IllegalAccessException e) {
            throw new Erro(e.getMessage());
        } catch (java.lang.reflect.InvocationTargetException e) {
            throw relancar(e);
        }
    }

    /**
     * Método da biblioteca num valor de tipo aberto (`qualquer`, `T`): o
     * tipo que o valor tem agora escolhe a função `tipo_método` daqui.
     */
    public static Object metodoAberto(Object alvo, String nome, Object... args) {
        if (args == null) args = new Object[] { null };
        if (alvo == null) throw new ErroDeNulo("chamada de `" + nome + "` num valor nulo");
        String quero = tipoDe(alvo) + "_" + nome;
        for (Method m : Gandr.class.getMethods()) {
            if (!m.getName().equals(quero) || !java.lang.reflect.Modifier.isStatic(m.getModifiers())) continue;
            Object[] todos = new Object[args.length + 1];
            todos[0] = alvo;
            System.arraycopy(args, 0, todos, 1, args.length);
            if (!aceita(m.getParameterTypes(), m.isVarArgs(), todos)) continue;
            try {
                return m.invoke(null, ajustar(m.getParameterTypes(), m.isVarArgs(), todos));
            } catch (IllegalAccessException e) {
                throw new Erro(e.getMessage());
            } catch (java.lang.reflect.InvocationTargetException e) {
                throw relancar(e);
            }
        }
        // um objeto de classe: o método dele mesmo
        return chamar(alvo, nome, Gandr.class, args);
    }

    /** Chama um valor de função guardado num `qualquer`. */
    @SuppressWarnings("unchecked")
    public static Object chamarValor(Object f, Object... args) {
        if (f instanceof Supplier<?> s && args.length == 0) return s.get();
        if (f instanceof Runnable r && args.length == 0) {
            r.run();
            return null;
        }
        if (f instanceof Function<?, ?> fn && args.length == 1) return ((Function<Object, Object>) fn).apply(args[0]);
        if (f instanceof Consumer<?> c && args.length == 1) {
            ((Consumer<Object>) c).accept(args[0]);
            return null;
        }
        if (f instanceof BiFunction<?, ?, ?> fn && args.length == 2) {
            return ((BiFunction<Object, Object, Object>) fn).apply(args[0], args[1]);
        }
        if (f instanceof BiConsumer<?, ?> c && args.length == 2) {
            ((BiConsumer<Object, Object>) c).accept(args[0], args[1]);
            return null;
        }
        for (java.lang.reflect.Method m : f.getClass().getMethods()) {
            if (!m.isDefault() && !java.lang.reflect.Modifier.isStatic(m.getModifiers())
                && m.getDeclaringClass().isInterface() && aceita(m.getParameterTypes(), false, args)) {
                try {
                    m.setAccessible(true);
                    return m.invoke(f, ajustar(m.getParameterTypes(), false, args));
                } catch (IllegalAccessException e) {
                    throw new Erro(e.getMessage());
                } catch (java.lang.reflect.InvocationTargetException e) {
                    throw relancar(e);
                }
            }
        }
        throw new ErroDeTipo("o valor não é uma função que aceite " + args.length + " argumento(s)");
    }

    private static boolean aceita(Class<?>[] ps, boolean varargs, Object[] args) {
        if (varargs) {
            if (args.length < ps.length - 1) return false;
            for (int i = 0; i < ps.length - 1; i++) if (!cabe(ps[i], args[i])) return false;
            return true;
        }
        if (ps.length != args.length) return false;
        for (int i = 0; i < ps.length; i++) if (!cabe(ps[i], args[i])) return false;
        return true;
    }

    private static boolean cabe(Class<?> p, Object a) {
        if (a == null) return !p.isPrimitive();
        if (p == long.class || p == int.class || p == short.class || p == byte.class) {
            return a instanceof Long || a instanceof Integer || a instanceof Short || a instanceof Byte;
        }
        if (p == double.class || p == float.class) return a instanceof Number;
        if (p == boolean.class) return a instanceof Boolean;
        if (p == char.class) return a instanceof Character;
        return p.isInstance(a) || (p == Double.class && a instanceof Long);
    }

    private static Object[] ajustar(Class<?>[] ps, boolean varargs, Object[] args) {
        if (varargs) {
            int fixos = ps.length - 1;
            Object[] r = new Object[ps.length];
            for (int i = 0; i < fixos; i++) r[i] = converterPara(ps[i], args[i]);
            Class<?> el = ps[fixos].getComponentType();
            Object resto = java.lang.reflect.Array.newInstance(el, args.length - fixos);
            for (int i = fixos; i < args.length; i++) {
                java.lang.reflect.Array.set(resto, i - fixos, converterPara(el, args[i]));
            }
            r[fixos] = resto;
            return r;
        }
        Object[] r = new Object[args.length];
        for (int i = 0; i < args.length; i++) r[i] = converterPara(ps[i], args[i]);
        return r;
    }

    private static Object converterPara(Class<?> p, Object v) {
        if (v == null) return null;
        if ((p == double.class || p == Double.class) && v instanceof Number n) return n.doubleValue();
        if (p == float.class && v instanceof Number n) return n.floatValue();
        if ((p == long.class || p == Long.class) && v instanceof Number n && !(v instanceof Double)) return n.longValue();
        if (p == int.class && v instanceof Number n) return n.intValue();
        if (p == short.class && v instanceof Number n) return n.shortValue();
        if (p == byte.class && v instanceof Number n) return n.byteValue();
        return v;
    }

    /** Um `qualquer` usado onde se espera um real. */
    public static double comoReal(Object v) {
        if (v instanceof Number n) return n.doubleValue();
        throw new ErroDeTipo("esperava um número e veio " + tipoDe(v));
    }

    /** Um `qualquer` usado onde se espera um inteiro. */
    public static long comoInteiro(Object v) {
        if (v instanceof Double d) {
            if (d != Math.floor(d)) throw new ErroDeTipo("esperava um inteiro e veio o real " + texto(d));
            return d.longValue();
        }
        if (v instanceof Number n) return n.longValue();
        throw new ErroDeTipo("esperava um inteiro e veio " + tipoDe(v));
    }

    /** Um `qualquer` usado onde se espera um lógico. */
    public static boolean comoLogico(Object v) {
        if (v instanceof Boolean b) return b;
        throw new ErroDeTipo("esperava um lógico e veio " + tipoDe(v));
    }

    /** Um `qualquer` usado onde se espera um caractere. */
    public static char comoCaractere(Object v) {
        if (v instanceof Character c) return c;
        throw new ErroDeTipo("esperava um caractere e veio " + tipoDe(v));
    }

    private static boolean inteiroDinamico(Object v) {
        return v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte;
    }

    /** Operação aritmética entre valores do tipo `qualquer`. */
    public static Object operar(String op, Object a, Object b) {
        if (op.equals("+") && (a instanceof String || b instanceof String)) return texto(a) + texto(b);
        if (op.equals("+") && a instanceof List<?> x && b instanceof List<?> y) {
            List<Object> r = new ArrayList<>(x);
            r.addAll(y);
            return r;
        }
        if (a instanceof BigInteger || b instanceof BigInteger) {
            if (!(a instanceof Double) && !(b instanceof Double)) {
                BigInteger x = a instanceof BigInteger g ? g : BigInteger.valueOf(((Number) a).longValue());
                BigInteger y = b instanceof BigInteger g ? g : BigInteger.valueOf(((Number) b).longValue());
                return switch (op) {
                    case "+" -> x.add(y);
                    case "-" -> x.subtract(y);
                    case "*" -> x.multiply(y);
                    case "/" -> x.divide(y);
                    case "%" -> x.mod(y);
                    default -> throw new ErroDeTipo("operador `" + op + "` não se aplica a inteiros grandes");
                };
            }
        }
        if (inteiroDinamico(a) && inteiroDinamico(b)) {
            long x = ((Number) a).longValue();
            long y = ((Number) b).longValue();
            return switch (op) {
                case "+" -> Math.addExact(x, y);
                case "-" -> Math.subtractExact(x, y);
                case "*" -> Math.multiplyExact(x, y);
                case "/" -> {
                    if (y == 0) throw new ErroAritmético("divisão por zero");
                    yield Math.floorDiv(x, y);
                }
                case "%" -> {
                    if (y == 0) throw new ErroAritmético("divisão por zero");
                    yield Math.floorMod(x, y);
                }
                case "&" -> x & y;
                case "|" -> x | y;
                case "^" -> x ^ y;
                case "<<" -> x << y;
                case ">>" -> x >> y;
                default -> throw new ErroDeTipo("operador `" + op + "` não se aplica");
            };
        }
        if (a instanceof Number na && b instanceof Number nb) {
            double x = na.doubleValue();
            double y = nb.doubleValue();
            return switch (op) {
                case "+" -> x + y;
                case "-" -> x - y;
                case "*" -> x * y;
                case "/" -> x / y;
                case "%" -> x % y;
                default -> throw new ErroDeTipo("operador `" + op + "` não se aplica a reais");
            };
        }
        throw new ErroDeTipo("operador `" + op + "` não se aplica a " + tipoDe(a) + " e " + tipoDe(b));
    }

    /** Comparação entre valores do tipo `qualquer`. */
    public static boolean compararDinamico(String op, Object a, Object b) {
        int c = ORDEM.compare(a, b);
        return switch (op) {
            case "<" -> c < 0;
            case "<=" -> c <= 0;
            case ">" -> c > 0;
            default -> c >= 0;
        };
    }

    /** O nome do tipo de um valor, como `tipoDe` do Gandr. */
    // ----- ambiente ------------------------------------------------------------------

    /**
     * Isolado como no corretor, nos testes e no editor web do Gandr: com a
     * variável de ambiente GANDR_ISOLADO=1 (ou -Dgandr.isolado=true), os
     * arquivos ficam só em memória, a rede, os programas externos e as
     * variáveis do sistema são recusados e os bytes "aleatórios" do `cripto`
     * saem de uma semente fixa.
     */
    public static final boolean ISOLADO = "1".equals(System.getenv("GANDR_ISOLADO"))
        || Boolean.getBoolean("gandr.isolado");
    static final long SEMENTE_ISOLADA = 0x5EED6A4D2026L;
    private static long bytesSorteados = 0;
    private static java.security.SecureRandom seguro;

    /** O erro E3064 de um recurso que o ambiente isolado não deixa usar. */
    static Erro bloqueado(String recurso) {
        return new Erro("este ambiente não deixa usar " + recurso);
    }

    /** `n` bytes do gerador seguro (ou da semente fixa, no ambiente isolado). */
    static byte[] bytesAleatorios(int n) {
        byte[] r = new byte[n];
        if (!ISOLADO) {
            if (seguro == null) seguro = new java.security.SecureRandom();
            seguro.nextBytes(r);
            return r;
        }
        int i = 0;
        while (i < n) {
            bytesSorteados++;
            long z = SEMENTE_ISOLADA + bytesSorteados * 0x9E3779B97F4A7C15L;
            z = (z ^ (z >>> 30)) * 0xBF58476D1CE4E5B9L;
            z = (z ^ (z >>> 27)) * 0x94D049BB133111EBL;
            z ^= z >>> 31;
            for (int k = 0; k < 8 && i < n; k++) r[i++] = (byte) (z >>> (8 * k));
        }
        return r;
    }

    /** Um argumento opcional de uma função com vários (`null` se ficou de fora). */
    static Object argumento(Object[] a, int i) {
        return i < a.length ? a[i] : null;
    }

    static long inteiroArg(Object v) {
        if (v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte) {
            return ((Number) v).longValue();
        }
        if (v == null) throw new ErroDeTipo("faltou um argumento inteiro");
        throw new ErroDeTipo("esperava inteiro, mas recebeu " + tipoDe(v));
    }

    static String textoArg(Object v) {
        if (v instanceof String s) return s;
        if (v instanceof Character c) return c.toString();
        if (v == null) throw new ErroDeTipo("faltou um argumento texto");
        throw new ErroDeTipo("esperava texto, mas recebeu " + tipoDe(v));
    }

    static String minusculoAscii(String t) {
        StringBuilder r = new StringBuilder(t.length());
        for (int i = 0; i < t.length(); i++) {
            char c = t.charAt(i);
            r.append(c >= 'A' && c <= 'Z' ? (char) (c + 32) : c);
        }
        return r.toString();
    }

    static String maiusculoAscii(String t) {
        StringBuilder r = new StringBuilder(t.length());
        for (int i = 0; i < t.length(); i++) {
            char c = t.charAt(i);
            r.append(c >= 'a' && c <= 'z' ? (char) (c - 32) : c);
        }
        return r.toString();
    }

    /** Bytes em UTF-8 lidos como texto, com U+FFFD no que não for UTF-8. */
    static String utf8(byte[] b, int de, int ate) {
        return new String(b, de, ate - de, java.nio.charset.StandardCharsets.UTF_8);
    }

    static byte[] utf8(String t) {
        return t.getBytes(java.nio.charset.StandardCharsets.UTF_8);
    }

    // ----- rede ----------------------------------------------------------------------

    static final long TEMPO_PADRAO_REDE = 30_000;
    static final long REDIRECIONAMENTOS_PADRAO = 5;
    static final int MAIOR_RESPOSTA = 64 << 20;

    static final class Url {
        String esquema = "", host = "", caminho = "/", consulta = "", fragmento = "";
        int porta;

        Url copia() {
            Url u = new Url();
            u.esquema = esquema;
            u.host = host;
            u.caminho = caminho;
            u.consulta = consulta;
            u.fragmento = fragmento;
            u.porta = porta;
            return u;
        }

        String alvo() {
            return consulta.isEmpty() ? caminho : caminho + "?" + consulta;
        }

        boolean portaPadrao() {
            return (esquema.equals("http") && porta == 80) || (esquema.equals("https") && porta == 443);
        }

        String hostCabecalho() {
            String h = host.contains(":") ? "[" + host + "]" : host;
            return portaPadrao() ? h : h + ":" + porta;
        }

        @Override
        public String toString() {
            return esquema + "://" + hostCabecalho() + alvo();
        }
    }

    static Erro erroRede(String oQue, String motivo) {
        return new Erro(oQue + ": " + motivo);
    }

    static Erro erroUrl(String url, String motivo) {
        return new Erro("a URL " + aspas(url) + " não é válida: " + motivo);
    }

    /** O motivo de uma falha de rede, em português, como na máquina do Gandr. */
    static String motivoRede(Throwable e) {
        String m = e.getMessage() == null ? "" : e.getMessage();
        String ml = minusculoAscii(m);
        if (e instanceof java.net.SocketTimeoutException) return "o tempo limite acabou antes da resposta";
        if (e instanceof java.net.ConnectException && ml.contains("timed out")) {
            return "o tempo limite acabou antes da resposta";
        }
        if (e instanceof java.net.ConnectException) return "a conexão foi recusada (não há servidor ouvindo nessa porta)";
        if (e instanceof java.net.BindException) {
            if (ml.contains("permission")) return "o sistema não deu permissão (portas abaixo de 1024 pedem administrador)";
            if (ml.contains("assign")) return "o endereço não existe nesta máquina";
            return "a porta já está em uso por outro programa";
        }
        if (e instanceof javax.net.ssl.SSLException) return "a conexão segura (TLS) falhou ou o certificado não é válido";
        if (e instanceof java.io.EOFException) return "a conexão terminou antes do esperado";
        if (e instanceof java.net.UnknownHostException) return "não encontrei o endereço do servidor \"" + m + "\"";
        if (ml.contains("connection reset")) return "o outro lado fechou a conexão de repente";
        if (ml.contains("broken pipe")) return "o outro lado já fechou a conexão";
        if (ml.contains("socket closed") || ml.contains("not connected")) return "a conexão não está aberta";
        if (ml.contains("permission denied")) return "o sistema não deu permissão (portas abaixo de 1024 pedem administrador)";
        return m.isEmpty() ? e.getClass().getSimpleName() : m;
    }

    static Url analisarUrl(String t) {
        t = t.strip();
        int sep = t.indexOf("://");
        if (sep < 0) throw erroUrl(t, "falta o esquema (http:// ou https://)");
        String esquema = minusculoAscii(t.substring(0, sep));
        String resto = t.substring(sep + 3);
        if (!esquema.equals("http") && !esquema.equals("https")) {
            throw erroUrl(t, "o esquema " + aspas(esquema) + " não é suportado (só http e https)");
        }
        String fragmento = "";
        int h = resto.indexOf('#');
        if (h >= 0) {
            fragmento = resto.substring(h + 1);
            resto = resto.substring(0, h);
        }
        int fim = resto.length();
        for (int i = 0; i < resto.length(); i++) {
            char c = resto.charAt(i);
            if (c == '/' || c == '?') {
                fim = i;
                break;
            }
        }
        String autoridade = resto.substring(0, fim);
        String alvo = resto.substring(fim);
        int arroba = autoridade.lastIndexOf('@');
        if (arroba >= 0) autoridade = autoridade.substring(arroba + 1);
        String host;
        String porta = null;
        if (autoridade.startsWith("[")) {
            int f = autoridade.indexOf(']');
            if (f < 0) throw erroUrl(t, "falta o ] do endereço IPv6");
            host = autoridade.substring(1, f);
            String depois = autoridade.substring(f + 1);
            if (depois.startsWith(":")) porta = depois.substring(1);
        } else {
            int dp = autoridade.lastIndexOf(':');
            if (dp >= 0) {
                host = autoridade.substring(0, dp);
                porta = autoridade.substring(dp + 1);
            } else {
                host = autoridade;
            }
        }
        if (host.isEmpty()) throw erroUrl(t, "falta o nome do servidor");
        int p;
        if (porta != null && !porta.isEmpty()) {
            String digitos = porta.startsWith("+") ? porta.substring(1) : porta;
            boolean ok = !digitos.isEmpty() && digitos.length() <= 5;
            for (int i = 0; ok && i < digitos.length(); i++) ok = digitos.charAt(i) >= '0' && digitos.charAt(i) <= '9';
            p = ok ? Integer.parseInt(digitos) : -1;
            if (p < 0 || p > 65535) throw erroUrl(t, "a porta " + aspas(porta) + " não é um número de 0 a 65535");
        } else {
            p = esquema.equals("https") ? 443 : 80;
        }
        Url u = new Url();
        u.esquema = esquema;
        u.host = minusculoAscii(host);
        u.porta = p;
        int q = alvo.indexOf('?');
        String caminho = q >= 0 ? alvo.substring(0, q) : alvo;
        u.consulta = q >= 0 ? alvo.substring(q + 1) : "";
        u.caminho = caminho.isEmpty() ? "/" : caminho;
        u.fragmento = fragmento;
        return u;
    }

    /** O `Location` de um redirecionamento, em relação à URL atual. */
    static Url resolverUrl(Url base, String destino) {
        if (destino.contains("://")) return analisarUrl(destino);
        if (destino.startsWith("//")) return analisarUrl(base.esquema + "://" + destino.substring(2));
        Url u = base.copia();
        u.fragmento = "";
        int q = destino.indexOf('?');
        String c = q >= 0 ? destino.substring(0, q) : destino;
        String consulta = q >= 0 ? destino.substring(q + 1) : "";
        if (c.isEmpty()) {
            u.consulta = consulta;
            return u;
        }
        if (c.startsWith("/")) {
            u.caminho = c;
        } else {
            int i = base.caminho.lastIndexOf('/');
            u.caminho = (i >= 0 ? base.caminho.substring(0, i + 1) : "/") + c;
        }
        u.consulta = consulta;
        return u;
    }

    static String codificarUrl(String t) {
        StringBuilder s = new StringBuilder();
        for (byte b : utf8(t)) {
            int c = b & 0xff;
            if ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '-' || c == '_'
                || c == '.' || c == '~') {
                s.append((char) c);
            } else {
                s.append('%').append(String.format("%02X", c));
            }
        }
        return s.toString();
    }

    private static int hexa(int c) {
        if (c >= '0' && c <= '9') return c - '0';
        if (c >= 'a' && c <= 'f') return c - 'a' + 10;
        if (c >= 'A' && c <= 'F') return c - 'A' + 10;
        return -1;
    }

    static String decodificarUrl(String t) {
        byte[] b = utf8(t);
        java.io.ByteArrayOutputStream v = new java.io.ByteArrayOutputStream(b.length);
        for (int i = 0; i < b.length; i++) {
            int c = b[i] & 0xff;
            if (c == '+') {
                v.write(' ');
            } else if (c == '%' && i + 2 < b.length) {
                int a = b[i + 1] & 0xff, z = b[i + 2] & 0xff;
                int x;
                if (a == '+') x = hexa(z);
                else x = hexa(a) < 0 || hexa(z) < 0 ? -1 : hexa(a) * 16 + hexa(z);
                if (x >= 0) {
                    v.write(x);
                    i += 2;
                } else {
                    v.write('%');
                }
            } else {
                v.write(c);
            }
        }
        byte[] r = v.toByteArray();
        return utf8(r, 0, r.length);
    }

    static Map<String, Object> parametrosUrl(String consulta) {
        Map<String, Object> d = new LinkedHashMap<>();
        for (String p : consulta.split("&", -1)) {
            if (p.isEmpty()) continue;
            int i = p.indexOf('=');
            String k = i >= 0 ? p.substring(0, i) : p;
            String v = i >= 0 ? p.substring(i + 1) : "";
            d.put(decodificarUrl(k), decodificarUrl(v));
        }
        return d;
    }

    /** O texto de um valor num cabeçalho ou formulário (texto sem aspas). */
    static String comoTexto(Object v) {
        return v instanceof String s ? s : texto(v);
    }

    static List<String[]> cabecalhosDe(Object v) {
        List<String[]> r = new ArrayList<>();
        if (v == null) return r;
        if (v instanceof Map<?, ?> m) {
            for (Map.Entry<?, ?> e : m.entrySet()) r.add(new String[] {comoTexto(e.getKey()), comoTexto(e.getValue())});
            return r;
        }
        throw new ErroDeTipo("os cabeçalhos vão num dicionário, como {\"Accept\": \"application/json\"}, mas recebeu "
            + tipoDe(v));
    }

    /** O corpo e o tipo dele: texto vai como está, dicionário e vetor em JSON. */
    static Object[] corpoDe(Object v) {
        if (v == null) return null;
        if (v instanceof String s) return new Object[] {utf8(s), "text/plain; charset=utf-8"};
        if (v instanceof Map<?, ?> || v instanceof List<?>) return new Object[] {utf8(formatos_json(v)), "application/json"};
        return new Object[] {utf8(texto(v)), "text/plain; charset=utf-8"};
    }

    static boolean temCabecalho(List<String[]> cs, String nome) {
        for (String[] c : cs) if (c[0].equalsIgnoreCase(nome)) return true;
        return false;
    }

    static String razaoIngles(long c) {
        return switch ((int) c) {
            case 100 -> "Continue";
            case 200 -> "OK";
            case 201 -> "Created";
            case 202 -> "Accepted";
            case 204 -> "No Content";
            case 301 -> "Moved Permanently";
            case 302 -> "Found";
            case 303 -> "See Other";
            case 304 -> "Not Modified";
            case 307 -> "Temporary Redirect";
            case 308 -> "Permanent Redirect";
            case 400 -> "Bad Request";
            case 401 -> "Unauthorized";
            case 403 -> "Forbidden";
            case 404 -> "Not Found";
            case 405 -> "Method Not Allowed";
            case 409 -> "Conflict";
            case 410 -> "Gone";
            case 413 -> "Payload Too Large";
            case 415 -> "Unsupported Media Type";
            case 418 -> "I'm a teapot";
            case 422 -> "Unprocessable Content";
            case 429 -> "Too Many Requests";
            case 500 -> "Internal Server Error";
            case 501 -> "Not Implemented";
            case 502 -> "Bad Gateway";
            case 503 -> "Service Unavailable";
            case 504 -> "Gateway Timeout";
            default -> "Unknown";
        };
    }

    public static String rede_mensagemDoEstado(long c) {
        if (c == 100) return "continue";
        if (c == 101) return "trocando de protocolo";
        if (c == 200) return "ok";
        if (c == 201) return "criado";
        if (c == 202) return "aceito";
        if (c == 204) return "sem conteúdo";
        if (c == 206) return "conteúdo parcial";
        if (c == 301) return "movido permanentemente";
        if (c == 302) return "encontrado em outro lugar";
        if (c == 303) return "veja outro endereço";
        if (c == 304) return "não modificado";
        if (c == 307) return "redirecionamento temporário";
        if (c == 308) return "redirecionamento permanente";
        if (c == 400) return "requisição inválida";
        if (c == 401) return "não autenticado";
        if (c == 403) return "proibido";
        if (c == 404) return "não encontrado";
        if (c == 405) return "método não permitido";
        if (c == 406) return "formato não aceito";
        if (c == 408) return "tempo da requisição esgotado";
        if (c == 409) return "conflito";
        if (c == 410) return "removido";
        if (c == 411) return "falta o tamanho do corpo";
        if (c == 413) return "corpo grande demais";
        if (c == 414) return "URL grande demais";
        if (c == 415) return "tipo de conteúdo não suportado";
        if (c == 418) return "sou um bule de chá";
        if (c == 422) return "conteúdo não processável";
        if (c == 429) return "requisições demais";
        if (c == 500) return "erro interno do servidor";
        if (c == 501) return "não implementado";
        if (c == 502) return "resposta inválida de outro servidor";
        if (c == 503) return "serviço indisponível";
        if (c == 504) return "tempo esgotado esperando outro servidor";
        if (c >= 100 && c < 200) return "informativo";
        if (c >= 200 && c < 300) return "sucesso";
        if (c >= 300 && c < 400) return "redirecionamento";
        if (c >= 400 && c < 500) return "erro do cliente";
        if (c >= 500 && c < 600) return "erro do servidor";
        return "código desconhecido";
    }

    /** A resposta de uma requisição: `r.estado`, `r.corpo`, `r.json()`. */
    static final class Resposta implements Nativo {
        public final long estado;
        public final String url;
        final List<String[]> cabecalhos;
        final byte[] bytes;

        Resposta(long estado, List<String[]> cabecalhos, byte[] bytes, String url) {
            this.estado = estado;
            this.cabecalhos = cabecalhos;
            this.bytes = bytes;
            this.url = url;
        }

        public String tipoGandr() {
            return "resposta";
        }

        public String mensagem() {
            return rede_mensagemDoEstado(estado);
        }

        public boolean ok() {
            return estado >= 200 && estado < 300;
        }

        public String corpo() {
            return utf8(bytes, 0, bytes.length);
        }

        public Map<String, Object> cabeçalhos() {
            Map<String, Object> d = new LinkedHashMap<>();
            for (String[] c : cabecalhos) d.put(minusculoAscii(c[0]), c[1]);
            return d;
        }

        String cabecalho(String nome) {
            for (int i = cabecalhos.size() - 1; i >= 0; i--) {
                if (cabecalhos.get(i)[0].equalsIgnoreCase(nome)) return cabecalhos.get(i)[1];
            }
            return null;
        }

        @Override
        public String toString() {
            return "<resposta " + estado + " (" + mensagem() + ")>";
        }
    }

    private static Resposta resposta(Object r) {
        if (r instanceof Resposta x) return x;
        throw new ErroDeTipo("esperava uma resposta, mas recebeu " + tipoDe(r));
    }

    public static String resposta_texto(Object r) {
        return resposta(r).corpo();
    }

    public static Object resposta_json(Object r) {
        return formatos_lerJson(resposta(r).corpo());
    }

    public static Object resposta_cabeçalho(Object r, Object nome) {
        return resposta(r).cabecalho(textoArg(nome));
    }

    /** "endereço:porta", como a máquina do Gandr mostra (IPv6 entre colchetes). */
    static String enderecoSocket(java.net.InetAddress a, int porta) {
        if (a == null) return "";
        String h = a.getHostAddress();
        int pct = h.indexOf('%');
        if (pct >= 0) h = h.substring(0, pct);
        if (a instanceof java.net.Inet6Address) return "[" + ipv6Curto(h) + "]:" + porta;
        return h + ":" + porta;
    }

    /** "0:0:0:0:0:0:0:1" vira "::1": a maior sequência de zeros some. */
    static String ipv6Curto(String h) {
        String[] g = h.split(":");
        if (g.length != 8) return h;
        for (int i = 0; i < 8; i++) g[i] = Long.toHexString(Long.parseLong(g[i], 16));
        int melhor = -1, tamanho = 0;
        for (int i = 0; i < 8;) {
            if (!g[i].equals("0")) {
                i++;
                continue;
            }
            int j = i;
            while (j < 8 && g[j].equals("0")) j++;
            if (j - i > tamanho && j - i > 1) {
                melhor = i;
                tamanho = j - i;
            }
            i = j;
        }
        if (melhor < 0) return String.join(":", g);
        String antes = String.join(":", java.util.Arrays.copyOfRange(g, 0, melhor));
        String depois = String.join(":", java.util.Arrays.copyOfRange(g, melhor + tamanho, 8));
        return antes + "::" + depois;
    }

    /** Conecta a `host:porta`, com tempo limite para conectar. */
    static java.net.Socket conectarTcp(String host, int porta, long tempoMs) {
        if (ISOLADO) throw bloqueado("a rede");
        String oQue = "não consegui conectar a " + host + ":" + porta;
        java.net.InetAddress[] enderecos;
        try {
            enderecos = java.net.InetAddress.getAllByName(host);
        } catch (java.net.UnknownHostException e) {
            throw erroRede(oQue, "não encontrei o endereço do servidor \"" + host + "\"");
        }
        java.io.IOException ultimo = null;
        for (java.net.InetAddress e : enderecos) {
            java.net.Socket s = new java.net.Socket();
            try {
                s.connect(new java.net.InetSocketAddress(e, porta), (int) Math.max(1, Math.min(tempoMs, Integer.MAX_VALUE)));
                s.setTcpNoDelay(true);
                return s;
            } catch (java.io.IOException x) {
                ultimo = x;
                try {
                    s.close();
                } catch (java.io.IOException ignorado) {
                }
            }
        }
        if (ultimo == null) throw erroRede(oQue, "não encontrei o endereço do servidor \"" + host + "\"");
        throw erroRede(oQue, motivoRede(ultimo));
    }

    private static int achar(byte[] dados, int de, int ate, byte[] alvo) {
        fora:
        for (int i = de; i + alvo.length <= ate; i++) {
            for (int k = 0; k < alvo.length; k++) if (dados[i + k] != alvo[k]) continue fora;
            return i;
        }
        return -1;
    }

    private static final byte[] CRLF = {'\r', '\n'};
    private static final byte[] FIM_CABECALHO = {'\r', '\n', '\r', '\n'};

    /** A primeira linha e os cabeçalhos de um bloco "linha\r\nk: v\r\n...". */
    static Object[] lerCabecalhos(String bloco) {
        String[] linhas = bloco.split("\n", -1);
        String primeira = linhas[0].endsWith("\r") ? linhas[0].substring(0, linhas[0].length() - 1) : linhas[0];
        List<String[]> cs = new ArrayList<>();
        for (int i = 1; i < linhas.length; i++) {
            String l = linhas[i];
            while (l.endsWith("\r")) l = l.substring(0, l.length() - 1);
            int dp = l.indexOf(':');
            if (dp < 0) continue;
            cs.add(new String[] {l.substring(0, dp).strip(), l.substring(dp + 1).strip()});
        }
        return new Object[] {primeira, cs};
    }

    /** O corpo em pedaços desfeito; `null` se ainda falta chegar o fim. */
    static byte[] desfazerPedacos(byte[] d, int de, int ate, Url url) {
        java.io.ByteArrayOutputStream corpo = new java.io.ByteArrayOutputStream();
        int i = de;
        while (true) {
            int fim = achar(d, i, ate, CRLF);
            if (fim < 0) return null;
            String linha = utf8(d, i, fim);
            int pv = linha.indexOf(';');
            String txt = (pv >= 0 ? linha.substring(0, pv) : linha).strip();
            int tamanho;
            try {
                if (txt.isEmpty() || txt.startsWith("-")) throw new NumberFormatException();
                tamanho = Integer.parseInt(txt, 16);
            } catch (NumberFormatException e) {
                throw erroRede("a resposta de " + url + " não é HTTP válido", "tamanho de pedaço inválido: " + aspas(txt));
            }
            i = fim + 2;
            if (tamanho == 0) return achar(d, i, ate, CRLF) >= 0 ? corpo.toByteArray() : null;
            if (ate < i + tamanho + 2) return null;
            corpo.write(d, i, tamanho);
            i += tamanho + 2;
        }
    }

    static Erro erroIo(Url url, long tempoMs, java.io.IOException e) {
        String motivo = e instanceof java.net.SocketTimeoutException
            ? "o tempo limite de " + tempoMs + " ms acabou antes da resposta" : motivoRede(e);
        return erroRede("a requisição para " + url + " falhou", motivo);
    }

    /** Uma requisição HTTP/1.1, sem seguir redirecionamentos (https com o TLS do Java). */
    static Resposta httpUmaVez(Url url, String metodo, Object[] corpo, List<String[]> cabecalhos, long tempoMs) {
        java.net.Socket s = conectarTcp(url.host, url.porta, tempoMs);
        try {
            s.setSoTimeout((int) Math.max(1, Math.min(tempoMs, Integer.MAX_VALUE)));
            if (url.esquema.equals("https")) {
                javax.net.ssl.SSLSocket t = (javax.net.ssl.SSLSocket) ((javax.net.ssl.SSLSocketFactory)
                    javax.net.ssl.SSLSocketFactory.getDefault()).createSocket(s, url.host, url.porta, true);
                javax.net.ssl.SSLParameters p = t.getSSLParameters();
                p.setEndpointIdentificationAlgorithm("HTTPS");
                t.setSSLParameters(p);
                t.startHandshake();
                s = t;
            }
            StringBuilder req = new StringBuilder();
            req.append(metodo).append(' ').append(url.alvo()).append(" HTTP/1.1\r\nHost: ").append(url.hostCabecalho())
                .append("\r\n");
            if (!temCabecalho(cabecalhos, "user-agent")) req.append("User-Agent: gandr\r\n");
            if (!temCabecalho(cabecalhos, "accept")) req.append("Accept: */*\r\n");
            req.append("Connection: close\r\n");
            for (String[] c : cabecalhos) {
                if (c[0].contains("\r") || c[0].contains("\n") || c[0].contains(":") || c[1].contains("\r")
                    || c[1].contains("\n")) {
                    throw erroRede("cabeçalho inválido", aspas(c[0]) + " não pode ter quebra de linha nem dois-pontos no nome");
                }
                req.append(c[0]).append(": ").append(c[1]).append("\r\n");
            }
            if (corpo != null) {
                if (!temCabecalho(cabecalhos, "content-type")) req.append("Content-Type: ").append(corpo[1]).append("\r\n");
                req.append("Content-Length: ").append(((byte[]) corpo[0]).length).append("\r\n");
            } else if (metodo.equals("POST") || metodo.equals("PUT") || metodo.equals("PATCH")) {
                req.append("Content-Length: 0\r\n");
            }
            req.append("\r\n");
            java.io.OutputStream out = s.getOutputStream();
            out.write(utf8(req.toString()));
            if (corpo != null) out.write((byte[]) corpo[0]);
            out.flush();
            java.io.InputStream in = s.getInputStream();
            byte[] dados = new byte[16 * 1024];
            int n = 0;
            byte[] buf = new byte[16 * 1024];
            int inicio = -1;
            long estado = 0;
            List<String[]> cs = null;
            while (true) {
                int lidos = in.read(buf);
                boolean fechou = lidos < 0;
                if (lidos > 0) {
                    if (n + lidos > dados.length) dados = java.util.Arrays.copyOf(dados, Math.max(dados.length * 2, n + lidos));
                    System.arraycopy(buf, 0, dados, n, lidos);
                    n += lidos;
                }
                if (n > MAIOR_RESPOSTA) throw erroRede("a resposta de " + url + " é grande demais", "passou de 64 MiB");
                if (cs == null) {
                    int fim = achar(dados, 0, n, FIM_CABECALHO);
                    if (fim >= 0) {
                        Object[] lc = lerCabecalhos(utf8(dados, 0, fim));
                        String linha = (String) lc[0];
                        String[] partes = linha.strip().split("\\s+");
                        if (!partes[0].startsWith("HTTP/")) {
                            throw erroRede("a resposta de " + url + " não é HTTP válido", "a primeira linha é " + aspas(linha));
                        }
                        try {
                            estado = Long.parseLong(partes.length > 1 ? partes[1] : "");
                        } catch (NumberFormatException e) {
                            throw erroRede("a resposta de " + url + " não é HTTP válido", "sem código de estado em " + aspas(linha));
                        }
                        if (estado >= 100 && estado < 200) {
                            System.arraycopy(dados, fim + 4, dados, 0, n - fim - 4);
                            n -= fim + 4;
                            continue;
                        }
                        @SuppressWarnings("unchecked")
                        List<String[]> lista = (List<String[]>) lc[1];
                        cs = lista;
                        inicio = fim + 4;
                    }
                }
                if (cs != null) {
                    boolean semCorpo = metodo.equals("HEAD") || estado == 204 || estado == 304;
                    boolean pedacos = false;
                    Integer tamanho = null;
                    for (String[] c : cs) {
                        if (c[0].equalsIgnoreCase("transfer-encoding") && minusculoAscii(c[1]).contains("chunked")) pedacos = true;
                        if (tamanho == null && c[0].equalsIgnoreCase("content-length")) {
                            try {
                                tamanho = Integer.parseInt(c[1]);
                                if (tamanho < 0) tamanho = null;
                            } catch (NumberFormatException e) {
                                tamanho = null;
                            }
                        }
                    }
                    byte[] c = null;
                    if (semCorpo) {
                        c = new byte[0];
                    } else if (pedacos) {
                        c = desfazerPedacos(dados, inicio, n, url);
                        if (c == null && fechou) {
                            throw erroRede("a resposta de " + url + " não é HTTP válido", "a conexão fechou no meio de um pedaço");
                        }
                    } else if (tamanho != null) {
                        if (n - inicio >= tamanho) {
                            c = java.util.Arrays.copyOfRange(dados, inicio, inicio + tamanho);
                        } else if (fechou) {
                            throw erroRede("a resposta de " + url + " não é HTTP válido",
                                "chegaram " + (n - inicio) + " dos " + tamanho + " bytes anunciados");
                        }
                    } else if (fechou) {
                        c = java.util.Arrays.copyOfRange(dados, inicio, n);
                    }
                    if (c != null) return new Resposta(estado, cs, c, url.toString());
                } else if (fechou) {
                    throw erroRede("a resposta de " + url + " não é HTTP válido", "a conexão fechou antes do fim dos cabeçalhos");
                }
            }
        } catch (java.io.IOException e) {
            throw erroIo(url, tempoMs, e);
        } finally {
            try {
                s.close();
            } catch (java.io.IOException ignorado) {
            }
        }
    }

    static Resposta executarRequisicao(String metodo, String endereco, Object[] corpo, List<String[]> cabecalhos,
                                       long tempoMs, long redirecionamentos) {
        metodo = maiusculoAscii(metodo);
        boolean valido = !metodo.isEmpty();
        for (int i = 0; valido && i < metodo.length(); i++) {
            char c = metodo.charAt(i);
            valido = (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z');
        }
        if (!valido) {
            throw erroRede("método HTTP inválido", aspas(metodo) + " não é um método (use GET, POST, PUT, PATCH ou DELETE)");
        }
        Url url = analisarUrl(endereco);
        if (ISOLADO) throw bloqueado("a rede");
        long seguidos = 0;
        while (true) {
            Resposta r = httpUmaVez(url, metodo, corpo, cabecalhos, tempoMs);
            String destino = r.cabecalho("location");
            boolean redireciona = (r.estado == 301 || r.estado == 302 || r.estado == 303 || r.estado == 307
                || r.estado == 308) && destino != null;
            if (!redireciona || redirecionamentos == 0) return r;
            if (seguidos >= redirecionamentos) {
                throw erroRede("a requisição para " + endereco + " falhou",
                    "redirecionamentos demais (mais de " + redirecionamentos + ")");
            }
            seguidos++;
            Url novo = resolverUrl(url, destino);
            if (r.estado == 303 || ((r.estado == 301 || r.estado == 302) && metodo.equals("POST"))) {
                metodo = "GET";
                corpo = null;
            }
            url = novo;
        }
    }

    static long tempoDe(Object v, long padrao) {
        if (v == null) return padrao;
        long n = inteiroArg(v);
        if (n <= 0) throw new ErroAritmético("o tempo limite precisa ser positivo (em milissegundos), mas é " + n);
        return n;
    }

    static long redirecionamentosDe(Object v) {
        if (v == null) return REDIRECIONAMENTOS_PADRAO;
        long n = inteiroArg(v);
        if (n < 0 || n > 50) throw new ErroAritmético("redirecionamentos vai de 0 a 50, mas é " + n);
        return n;
    }

    static Resposta requisicao(String metodo, Object[] a, boolean comCorpo) {
        String url = textoArg(argumento(a, 0));
        int d = comCorpo ? 1 : 0;
        Object[] corpo = comCorpo ? corpoDe(argumento(a, 1)) : null;
        List<String[]> cs = cabecalhosDe(argumento(a, 1 + d));
        long tempo = tempoDe(argumento(a, 2 + d), TEMPO_PADRAO_REDE);
        long redir = redirecionamentosDe(argumento(a, 3 + d));
        return executarRequisicao(metodo, url, corpo, cs, tempo, redir);
    }

    public static Object rede_obter(Object... a) {
        return requisicao("GET", a, false);
    }

    public static Object rede_enviar(Object... a) {
        return requisicao("POST", a, true);
    }

    public static Object rede_atualizar(Object... a) {
        return requisicao("PUT", a, true);
    }

    public static Object rede_modificar(Object... a) {
        return requisicao("PATCH", a, true);
    }

    public static Object rede_remover(Object... a) {
        return requisicao("DELETE", a, false);
    }

    public static Object rede_requisição(Object... a) {
        String metodo = textoArg(argumento(a, 0));
        return requisicao(metodo, java.util.Arrays.copyOfRange(a, Math.min(1, a.length), a.length), true);
    }

    /** O texto de uma URL, para outros módulos (o `brasil` consulta o ViaCEP). */
    static Resposta obterTexto(String url) {
        List<String[]> cs = new ArrayList<>();
        cs.add(new String[] {"Accept", "application/json"});
        return executarRequisicao("GET", url, null, cs, TEMPO_PADRAO_REDE, REDIRECIONAMENTOS_PADRAO);
    }

    public static Map<String, Object> rede_analisarUrl(String t) {
        Url u = analisarUrl(t);
        Map<String, Object> d = new LinkedHashMap<>();
        d.put("esquema", u.esquema);
        d.put("host", u.host);
        d.put("porta", (long) u.porta);
        d.put("caminho", u.caminho);
        d.put("consulta", u.consulta);
        d.put("fragmento", u.fragmento);
        d.put("parâmetros", parametrosUrl(u.consulta));
        return d;
    }

    public static String rede_codificarUrl(String t) {
        return codificarUrl(t);
    }

    public static String rede_decodificarUrl(String t) {
        return decodificarUrl(t);
    }

    public static String rede_codificarFormulário(Map<?, ?> d) {
        StringJoiner j = new StringJoiner("&");
        for (Map.Entry<?, ?> e : d.entrySet()) {
            j.add(codificarUrl(comoTexto(e.getKey())) + "=" + codificarUrl(comoTexto(e.getValue())));
        }
        return j.toString();
    }

    public static boolean rede_disponível() {
        return !ISOLADO;
    }

    /** O https usa o TLS do próprio Java: está disponível onde a rede estiver. */
    public static boolean rede_httpsDisponível() {
        return !ISOLADO;
    }

    // ----- cliente com URL base ----------------------------------------------------

    static final class ClienteHttp implements Nativo {
        final String base;
        final List<String[]> cabecalhos;
        final long tempoMs;

        ClienteHttp(String base, List<String[]> cabecalhos, long tempoMs) {
            this.base = base;
            this.cabecalhos = cabecalhos;
            this.tempoMs = tempoMs;
        }

        public String tipoGandr() {
            return "clienteHttp";
        }

        @Override
        public String toString() {
            return "<clienteHttp \"" + base + "\">";
        }
    }

    public static Object rede_cliente(Object... a) {
        String base = "";
        if (argumento(a, 0) != null) {
            base = textoArg(a[0]);
            while (base.endsWith("/")) base = base.substring(0, base.length() - 1);
        }
        if (!base.isEmpty()) analisarUrl(base);
        return new ClienteHttp(base, cabecalhosDe(argumento(a, 1)), tempoDe(argumento(a, 2), TEMPO_PADRAO_REDE));
    }

    static String juntarUrl(String base, String caminho) {
        if (caminho.contains("://") || base.isEmpty()) return caminho;
        if (caminho.isEmpty()) return base;
        boolean b = base.endsWith("/"), c = caminho.startsWith("/");
        if (b && c) return base + caminho.substring(1);
        if (!b && !c) return base + "/" + caminho;
        return base + caminho;
    }

    private static ClienteHttp clienteHttp(Object c) {
        if (c instanceof ClienteHttp x) return x;
        throw new ErroDeTipo("esperava um cliente HTTP, mas recebeu " + tipoDe(c));
    }

    static Resposta peloCliente(String metodo, Object c, Object[] a, boolean comCorpo) {
        ClienteHttp cl = clienteHttp(c);
        String caminho = argumento(a, 0) == null ? "" : textoArg(a[0]);
        int d = comCorpo ? 1 : 0;
        Object[] corpo = comCorpo ? corpoDe(argumento(a, 1)) : null;
        List<String[]> extras = cabecalhosDe(argumento(a, 1 + d));
        List<String[]> cs = new ArrayList<>();
        for (String[] x : cl.cabecalhos) if (!temCabecalho(extras, x[0])) cs.add(x);
        cs.addAll(extras);
        return executarRequisicao(metodo, juntarUrl(cl.base, caminho), corpo, cs, cl.tempoMs, REDIRECIONAMENTOS_PADRAO);
    }

    public static Object clienteHttp_obter(Object c, Object... a) {
        return peloCliente("GET", c, a, false);
    }

    public static Object clienteHttp_enviar(Object c, Object... a) {
        return peloCliente("POST", c, a, true);
    }

    public static Object clienteHttp_atualizar(Object c, Object... a) {
        return peloCliente("PUT", c, a, true);
    }

    public static Object clienteHttp_modificar(Object c, Object... a) {
        return peloCliente("PATCH", c, a, true);
    }

    public static Object clienteHttp_remover(Object c, Object... a) {
        return peloCliente("DELETE", c, a, false);
    }

    public static void clienteHttp_cabeçalho(Object c, Object k, Object v) {
        ClienteHttp cl = clienteHttp(c);
        String nome = textoArg(k);
        String valor = textoArg(v);
        cl.cabecalhos.removeIf(x -> x[0].equalsIgnoreCase(nome));
        cl.cabecalhos.add(new String[] {nome, valor});
    }

    // ----- conexão TCP -------------------------------------------------------------

    static final class Conexao implements Nativo {
        java.net.Socket s;
        final String remoto, local;
        byte[] buffer = new byte[0];
        boolean terminou;

        Conexao(java.net.Socket s) {
            this.s = s;
            this.remoto = enderecoSocket(s.getInetAddress(), s.getPort());
            this.local = enderecoSocket(s.getLocalAddress(), s.getLocalPort());
        }

        public String tipoGandr() {
            return "conexão";
        }

        @Override
        public String toString() {
            return "<conexão com " + remoto + (s != null ? "" : " fechada") + ">";
        }

        java.net.Socket aberta() {
            if (s == null) throw new ErroAritmético("a conexão com " + remoto + " já foi fechada");
            return s;
        }

        Erro erro(String oQue, java.io.IOException e) {
            return erroRede("não consegui " + oQue + " (conexão com " + remoto + ")", motivoRede(e));
        }

        /** Lê mais um pouco para o buffer; falso se o outro lado fechou. */
        boolean encher() {
            if (terminou) return false;
            byte[] buf = new byte[8192];
            int n;
            try {
                n = aberta().getInputStream().read(buf);
            } catch (java.io.IOException e) {
                throw erro("ler", e);
            }
            if (n < 0) {
                terminou = true;
                return false;
            }
            byte[] b = java.util.Arrays.copyOf(buffer, buffer.length + n);
            System.arraycopy(buf, 0, b, buffer.length, n);
            buffer = b;
            return true;
        }

        /** Tira até `n` bytes do buffer sem cortar um caractere ao meio (salvo no fim). */
        String tirar(int n) {
            int fim = Math.min(n, buffer.length);
            if (!terminou && fim > 0) {
                int i = fim - 1;
                while (i > 0 && (buffer[i] & 0xC0) == 0x80 && fim - i < 4) i--;
                int lider = buffer[i] & 0xff;
                int precisa = lider >= 0xF0 ? 4 : lider >= 0xE0 ? 3 : lider >= 0xC0 ? 2 : 1;
                if (i > 0 && fim - i < precisa) fim = i;
            }
            String t = utf8(buffer, 0, fim);
            buffer = java.util.Arrays.copyOfRange(buffer, fim, buffer.length);
            return t;
        }
    }

    private static Conexao conexao(Object c) {
        if (c instanceof Conexao x) return x;
        throw new ErroDeTipo("esperava uma conexão, mas recebeu " + tipoDe(c));
    }

    public static Object rede_conectar(Object... a) {
        String host = textoArg(argumento(a, 0));
        long porta = inteiroArg(argumento(a, 1));
        if (porta < 0 || porta > 65535) throw new ErroAritmético("a porta vai de 0 a 65535, mas é " + porta);
        Object t = argumento(a, 2);
        long tempo = tempoDe(t, TEMPO_PADRAO_REDE);
        java.net.Socket s = conectarTcp(host, (int) porta, tempo);
        if (t != null) {
            try {
                s.setSoTimeout((int) Math.min(tempo, Integer.MAX_VALUE));
            } catch (java.io.IOException ignorado) {
            }
        }
        return new Conexao(s);
    }

    private static void escreverConexao(Object c, Object t, boolean quebra) {
        Conexao e = conexao(c);
        String s = t == null ? "" : comoTexto(t);
        if (quebra) s += "\n";
        try {
            java.io.OutputStream out = e.aberta().getOutputStream();
            out.write(utf8(s));
            out.flush();
        } catch (java.io.IOException x) {
            throw e.erro("escrever", x);
        }
    }

    public static void conexão_escrever(Object c, Object... a) {
        escreverConexao(c, argumento(a, 0), false);
    }

    public static void conexão_escreverLinha(Object c, Object... a) {
        escreverConexao(c, argumento(a, 0), true);
    }

    public static String conexão_ler(Object c, Object... a) {
        Conexao e = conexao(c);
        int maximo = argumento(a, 0) == null ? 4096 : (int) Math.max(1, Math.min(inteiroArg(a[0]), Integer.MAX_VALUE));
        if (e.buffer.length == 0) e.encher();
        return e.tirar(maximo);
    }

    public static String conexão_lerLinha(Object c) {
        Conexao e = conexao(c);
        while (true) {
            for (int i = 0; i < e.buffer.length; i++) {
                if (e.buffer[i] == '\n') {
                    String t = utf8(e.buffer, 0, i);
                    e.buffer = java.util.Arrays.copyOfRange(e.buffer, i + 1, e.buffer.length);
                    return t.endsWith("\r") ? t.substring(0, t.length() - 1) : t;
                }
            }
            if (!e.encher()) {
                if (e.buffer.length == 0) return null;
                String t = utf8(e.buffer, 0, e.buffer.length);
                e.buffer = new byte[0];
                return t;
            }
        }
    }

    public static String conexão_lerTudo(Object c) {
        Conexao e = conexao(c);
        while (e.encher()) {
            if (e.buffer.length > MAIOR_RESPOSTA) throw erroRede("a conexão mandou dados demais", "passou de 64 MiB");
        }
        return e.tirar(e.buffer.length);
    }

    public static void conexão_tempoLimite(Object c, Object... a) {
        Conexao e = conexao(c);
        Object t = argumento(a, 0);
        long ms = t == null ? 0 : tempoDe(t, 0);
        try {
            e.aberta().setSoTimeout((int) Math.min(ms, Integer.MAX_VALUE));
        } catch (java.io.IOException x) {
            throw e.erro("mudar o tempo limite", x);
        }
    }

    public static String conexão_remoto(Object c) {
        return conexao(c).remoto;
    }

    public static String conexão_local(Object c) {
        return conexao(c).local;
    }

    public static void conexão_fechar(Object c) {
        Conexao e = conexao(c);
        if (e.s != null) {
            try {
                e.s.close();
            } catch (java.io.IOException ignorado) {
            }
            e.s = null;
        }
    }

    public static void conexão_finalizar(Object c) {
        conexão_fechar(c);
    }

    public static boolean conexão_fechada(Object c) {
        return conexao(c).s == null;
    }

    // ----- servidor TCP e HTTP ---------------------------------------------------------

    static final class Servidor implements Nativo {
        java.net.ServerSocket s;
        final int porta;

        Servidor(java.net.ServerSocket s) {
            this.s = s;
            this.porta = s.getLocalPort();
        }

        public String tipoGandr() {
            return "servidor";
        }

        @Override
        public String toString() {
            return "<servidor na porta " + porta + (s != null ? "" : " fechado") + ">";
        }

        java.net.Socket aceitar() {
            if (s == null) throw new ErroAritmético("o servidor da porta " + porta + " já foi fechado");
            try {
                java.net.Socket c = s.accept();
                c.setTcpNoDelay(true);
                return c;
            } catch (java.io.IOException e) {
                throw erroRede("não consegui aceitar a conexão", motivoRede(e));
            }
        }
    }

    private static Servidor servidor(Object c) {
        if (c instanceof Servidor x) return x;
        throw new ErroDeTipo("esperava um servidor, mas recebeu " + tipoDe(c));
    }

    static Servidor ouvirTcp(String endereco, long porta) {
        if (porta < 0 || porta > 65535) throw new ErroAritmético("a porta vai de 0 a 65535, mas é " + porta);
        if (ISOLADO) throw bloqueado("a rede");
        try {
            java.net.ServerSocket s = new java.net.ServerSocket();
            s.setReuseAddress(true);
            s.bind(new java.net.InetSocketAddress(endereco, (int) porta));
            return new Servidor(s);
        } catch (java.io.IOException e) {
            throw erroRede("não consegui ouvir a porta " + porta, motivoRede(e));
        }
    }

    public static Object rede_ouvir(Object... a) {
        long porta = inteiroArg(argumento(a, 0));
        String endereco = argumento(a, 1) == null ? "127.0.0.1" : textoArg(a[1]);
        return ouvirTcp(endereco, porta);
    }

    public static Object servidor_aceitar(Object s) {
        return new Conexao(servidor(s).aceitar());
    }

    public static long servidor_porta(Object s) {
        return servidor(s).porta;
    }

    public static void servidor_fechar(Object s) {
        Servidor x = servidor(s);
        if (x.s != null) {
            try {
                x.s.close();
            } catch (java.io.IOException ignorado) {
            }
            x.s = null;
        }
    }

    public static void servidor_finalizar(Object s) {
        servidor_fechar(s);
    }

    /** Uma requisição HTTP inteira: [linha, cabeçalhos, corpo], ou `null`. */
    static Object[] lerRequisicao(java.io.InputStream in) throws java.io.IOException {
        byte[] dados = new byte[8192];
        int n = 0;
        byte[] buf = new byte[8192];
        while (true) {
            int fim = achar(dados, 0, n, FIM_CABECALHO);
            if (fim >= 0) {
                Object[] lc = lerCabecalhos(utf8(dados, 0, fim));
                @SuppressWarnings("unchecked")
                List<String[]> cs = (List<String[]>) lc[1];
                int tamanho = 0;
                for (String[] c : cs) {
                    if (c[0].equalsIgnoreCase("content-length")) {
                        try {
                            tamanho = Math.max(0, Math.min(Integer.parseInt(c[1]), MAIOR_RESPOSTA));
                        } catch (NumberFormatException e) {
                            tamanho = 0;
                        }
                        break;
                    }
                }
                while (n < fim + 4 + tamanho) {
                    int l = in.read(buf);
                    if (l < 0) break;
                    if (n + l > dados.length) dados = java.util.Arrays.copyOf(dados, Math.max(dados.length * 2, n + l));
                    System.arraycopy(buf, 0, dados, n, l);
                    n += l;
                }
                byte[] corpo = java.util.Arrays.copyOfRange(dados, fim + 4, Math.min(n, fim + 4 + tamanho));
                return new Object[] {lc[0], cs, corpo};
            }
            int l = in.read(buf);
            if (l < 0) return null;
            if (n + l > dados.length) dados = java.util.Arrays.copyOf(dados, Math.max(dados.length * 2, n + l));
            System.arraycopy(buf, 0, dados, n, l);
            n += l;
            if (n > MAIOR_RESPOSTA) return null;
        }
    }

    /** A resposta HTTP para o que o tratador devolveu. */
    static byte[] montarResposta(Object v) {
        long estado = 200;
        List<String[]> cabecalhos = new ArrayList<>();
        Object corpoV = v;
        if (v instanceof Map<?, ?> d && (d.get("estado") != null || d.get("corpo") != null)) {
            Object e = d.get("estado");
            if (e != null) {
                if (!(e instanceof Long n) || n < 100 || n >= 1000) {
                    throw new ErroDeTipo("o \"estado\" da resposta é um inteiro de 100 a 999, mas recebeu " + tipoDe(e));
                }
                estado = n;
            }
            cabecalhos = cabecalhosDe(d.get("cabeçalhos"));
            corpoV = d.get("corpo");
        }
        Object[] corpo;
        if (corpoV == null) {
            if (estado == 200) estado = 204;
            corpo = null;
        } else {
            corpo = corpoDe(corpoV);
        }
        StringBuilder s = new StringBuilder("HTTP/1.1 " + estado + " " + razaoIngles(estado)
            + "\r\nServer: gandr\r\nConnection: close\r\n");
        byte[] bytes = corpo == null ? new byte[0] : (byte[]) corpo[0];
        String tipo = corpo == null ? "" : (String) corpo[1];
        if (!tipo.isEmpty() && !temCabecalho(cabecalhos, "content-type")) s.append("Content-Type: ").append(tipo).append("\r\n");
        for (String[] c : cabecalhos) {
            if (c[0].contains("\r") || c[0].contains("\n") || c[1].contains("\r") || c[1].contains("\n")) {
                throw new ErroAritmético("o cabeçalho " + aspas(c[0]) + " da resposta tem quebra de linha");
            }
            if (!c[0].equalsIgnoreCase("content-length") && !c[0].equalsIgnoreCase("connection")) {
                s.append(c[0]).append(": ").append(c[1]).append("\r\n");
            }
        }
        s.append("Content-Length: ").append(bytes.length).append("\r\n\r\n");
        byte[] cab = utf8(s.toString());
        byte[] r = java.util.Arrays.copyOf(cab, cab.length + bytes.length);
        System.arraycopy(bytes, 0, r, cab.length, bytes.length);
        return r;
    }

    public static long rede_servirHttp(Object portaOuServidor, Function<Map<String, Object>, Object> tratador,
                                       Object... a) {
        Long maximo = argumento(a, 0) == null ? null : Math.max(0, inteiroArg(a[0]));
        Servidor srv;
        if (portaOuServidor instanceof Long || portaOuServidor instanceof Integer) {
            String endereco = argumento(a, 1) == null ? "127.0.0.1" : textoArg(a[1]);
            srv = ouvirTcp(endereco, inteiroArg(portaOuServidor));
        } else if (portaOuServidor instanceof Servidor s) {
            srv = s;
        } else {
            throw new ErroDeTipo("esperava uma porta ou um servidor de rede.ouvir, mas recebeu " + tipoDe(portaOuServidor));
        }
        long atendidas = 0;
        while (maximo == null || atendidas < maximo) {
            java.net.Socket con = srv.aceitar();
            try {
                con.setSoTimeout((int) TEMPO_PADRAO_REDE);
                String remoto = enderecoSocket(con.getInetAddress(), con.getPort());
                Object[] req;
                try {
                    req = lerRequisicao(con.getInputStream());
                } catch (java.io.IOException e) {
                    req = null;
                }
                if (req == null) continue;
                String[] partes = ((String) req[0]).strip().split("\\s+");
                String metodo = partes.length > 0 ? partes[0] : "";
                String alvo = partes.length > 1 ? partes[1] : "/";
                int q = alvo.indexOf('?');
                String caminho = q >= 0 ? alvo.substring(0, q) : alvo;
                String consulta = q >= 0 ? alvo.substring(q + 1) : "";
                @SuppressWarnings("unchecked")
                List<String[]> cs = (List<String[]>) req[1];
                Map<String, Object> cab = new LinkedHashMap<>();
                for (String[] c : cs) cab.put(minusculoAscii(c[0]), c[1]);
                byte[] corpo = (byte[]) req[2];
                Map<String, Object> d = new LinkedHashMap<>();
                d.put("método", metodo);
                d.put("caminho", decodificarUrl(caminho.replace("+", "%2B")));
                d.put("consulta", consulta);
                d.put("parâmetros", parametrosUrl(consulta));
                d.put("cabeçalhos", cab);
                d.put("corpo", utf8(corpo, 0, corpo.length));
                d.put("remoto", remoto);
                atendidas++;
                byte[] bytes;
                try {
                    bytes = montarResposta(tratador.apply(d));
                } catch (RuntimeException e) {
                    try {
                        con.getOutputStream().write(utf8(
                            "HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"));
                    } catch (java.io.IOException ignorado) {
                    }
                    throw e;
                }
                try {
                    con.getOutputStream().write(bytes);
                    con.getOutputStream().flush();
                } catch (java.io.IOException ignorado) {
                }
            } catch (java.io.IOException ignorado) {
            } finally {
                try {
                    con.close();
                } catch (java.io.IOException ignorado) {
                }
            }
        }
        return atendidas;
    }

    // arquivos

    /** Arquivos em memória do ambiente isolado: caminho como foi escrito e conteúdo. */
    private static final Map<String, String> MEMORIA = new HashMap<>();
    /** Pastas criadas com `arquivos.criarPasta` no ambiente isolado. */
    private static final Set<String> PASTAS = new HashSet<>();
    /** Marca dos arquivos binários guardados em memória (um caractere por byte depois dela). */
    private static final int MARCA_BINARIO = 0x10FFFE;

    /** O erro E3060 de um arquivo que não pôde ser usado. */
    static ErroDeArquivo erroArquivo(String caminho, String motivo) {
        return new ErroDeArquivo("não consegui usar o arquivo \"" + caminho + "\": " + motivo);
    }

    static ErroDeArquivo naoExiste(String caminho) {
        return erroArquivo(caminho, "o arquivo não existe");
    }

    /** O motivo de uma falha do disco, com as mesmas palavras da máquina do Gandr. */
    static String motivoDisco(java.io.IOException e) {
        if (e instanceof java.nio.file.NoSuchFileException || e instanceof java.io.FileNotFoundException) {
            return "o arquivo não existe";
        }
        if (e instanceof java.nio.file.AccessDeniedException) return "sem permissão";
        if (e instanceof java.nio.file.FileAlreadyExistsException) return "já existe";
        if (e instanceof java.nio.file.DirectoryNotEmptyException) return "a pasta não está vazia";
        if (e instanceof java.nio.file.NotDirectoryException) return "uma parte do caminho não é uma pasta";
        if (e instanceof java.nio.charset.CharacterCodingException) return "o conteúdo não é texto válido (UTF-8)";
        String m = e instanceof java.nio.file.FileSystemException f && f.getReason() != null
            ? f.getReason() : String.valueOf(e.getMessage());
        String l = m.toLowerCase(Locale.ROOT);
        if (l.contains("is a directory")) return "é uma pasta, não um arquivo";
        if (l.contains("not a directory")) return "uma parte do caminho não é uma pasta";
        if (l.contains("permission denied") || l.contains("operation not permitted")) return "sem permissão";
        if (l.contains("no space left")) return "o disco está cheio";
        if (l.contains("read-only file system")) return "o disco só permite leitura";
        if (l.contains("file name too long") || l.contains("invalid argument")) return "o caminho é inválido";
        if (l.contains("directory not empty")) return "a pasta não está vazia";
        if (l.contains("no such file")) return "o arquivo não existe";
        return "erro do sistema operacional";
    }

    static java.nio.file.Path caminhoDisco(String c) {
        try {
            return java.nio.file.Path.of(c);
        } catch (java.nio.file.InvalidPathException e) {
            throw erroArquivo(c, "o caminho é inválido");
        }
    }

    /** Pasta dos arquivos em memória: sem "./" no começo nem "/" no fim; a atual é o texto vazio. */
    static String pastaEmMemoria(String pasta) {
        int fim = pasta.length();
        while (fim > 0 && pasta.charAt(fim - 1) == '/') fim--;
        String p = pasta.substring(0, fim);
        if (p.startsWith("./")) p = p.substring(2);
        return p.equals(".") ? "" : p;
    }

    /** Ordem de pontos de código, como a ordem dos textos no Rust. */
    static int compararCodigos(String a, String b) {
        int i = 0, j = 0;
        while (i < a.length() && j < b.length()) {
            int x = a.codePointAt(i), y = b.codePointAt(j);
            if (x != y) return Integer.compare(x, y);
            i += Character.charCount(x);
            j += Character.charCount(y);
        }
        return Integer.compare(a.length() - i, b.length() - j);
    }

    static String lerArquivo(String c) {
        if (ISOLADO) {
            String t = MEMORIA.get(c);
            if (t == null) throw naoExiste(c);
            return t;
        }
        try {
            byte[] b = java.nio.file.Files.readAllBytes(caminhoDisco(c));
            java.nio.charset.CharsetDecoder d = java.nio.charset.StandardCharsets.UTF_8.newDecoder()
                .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT);
            return d.decode(java.nio.ByteBuffer.wrap(b)).toString();
        } catch (java.io.IOException e) {
            throw erroArquivo(c, motivoDisco(e));
        }
    }

    static void gravarArquivo(String c, String t, boolean acrescentar) {
        if (ISOLADO) {
            MEMORIA.put(c, (acrescentar ? MEMORIA.getOrDefault(c, "") : "") + t);
            return;
        }
        try {
            java.nio.file.Path p = caminhoDisco(c);
            byte[] b = t.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            if (acrescentar) {
                java.nio.file.Files.write(p, b, java.nio.file.StandardOpenOption.CREATE,
                    java.nio.file.StandardOpenOption.APPEND, java.nio.file.StandardOpenOption.WRITE);
            } else {
                java.nio.file.Files.write(p, b);
            }
        } catch (java.io.IOException e) {
            throw erroArquivo(c, motivoDisco(e));
        }
    }

    static boolean existeArquivo(String c) {
        if (ISOLADO) return MEMORIA.containsKey(c);
        try {
            return java.nio.file.Files.exists(java.nio.file.Path.of(c));
        } catch (java.nio.file.InvalidPathException e) {
            return false;
        }
    }

    static void removerArquivo(String c) {
        if (ISOLADO) {
            if (MEMORIA.remove(c) == null) throw naoExiste(c);
            return;
        }
        java.nio.file.Path p = caminhoDisco(c);
        if (java.nio.file.Files.isDirectory(p, java.nio.file.LinkOption.NOFOLLOW_LINKS)) {
            throw erroArquivo(c, "é uma pasta, não um arquivo");
        }
        try {
            java.nio.file.Files.delete(p);
        } catch (java.io.IOException e) {
            throw erroArquivo(c, motivoDisco(e));
        }
    }

    static List<String> listarPasta(String pasta) {
        List<String> nomes = new ArrayList<>();
        if (ISOLADO) {
            String base = pastaEmMemoria(pasta);
            boolean existe = base.isEmpty() || PASTAS.contains(base);
            List<String> todos = new ArrayList<>(MEMORIA.keySet());
            todos.addAll(PASTAS);
            for (String caminho : todos) {
                String c = caminho.startsWith("./") ? caminho.substring(2) : caminho;
                String resto = null;
                if (base.isEmpty()) {
                    resto = c;
                } else if (c.startsWith(base) && c.startsWith("/", base.length())) {
                    resto = c.substring(base.length() + 1);
                }
                if (resto != null) {
                    int barra = resto.indexOf('/');
                    String nome = barra < 0 ? resto : resto.substring(0, barra);
                    if (!nome.isEmpty() && !nomes.contains(nome)) nomes.add(nome);
                }
            }
            if (nomes.isEmpty() && !existe) throw naoExiste(pasta);
        } else {
            try (java.util.stream.Stream<java.nio.file.Path> s = java.nio.file.Files.list(caminhoDisco(pasta))) {
                s.forEach(p -> nomes.add(p.getFileName().toString()));
            } catch (java.io.IOException e) {
                throw erroArquivo(pasta, motivoDisco(e));
            } catch (java.io.UncheckedIOException e) {
                throw erroArquivo(pasta, motivoDisco(e.getCause()));
            }
        }
        nomes.sort(Gandr::compararCodigos);
        return nomes;
    }

    static void apagarCaminho(String c) {
        if (ISOLADO) {
            if (MEMORIA.containsKey(c)) {
                removerArquivo(c);
                return;
            }
            String base = pastaEmMemoria(c);
            String prefixo = base + "/";
            for (String k : MEMORIA.keySet()) {
                if (k.startsWith(prefixo)) throw erroArquivo(c, "a pasta não está vazia");
            }
            for (String k : PASTAS) {
                if (k.startsWith(prefixo)) throw erroArquivo(c, "a pasta não está vazia");
            }
            if (PASTAS.remove(base)) return;
            removerArquivo(c);
            return;
        }
        try {
            java.nio.file.Files.delete(caminhoDisco(c));
        } catch (java.io.IOException e) {
            throw erroArquivo(c, motivoDisco(e));
        }
    }

    static boolean ePasta(String c) {
        if (ISOLADO) {
            String base = pastaEmMemoria(c);
            if (base.isEmpty()) return true;
            if (PASTAS.contains(base)) return true;
            String prefixo = base + "/";
            for (String k : MEMORIA.keySet()) {
                if (k.startsWith(prefixo)) return true;
            }
            return false;
        }
        try {
            return java.nio.file.Files.isDirectory(java.nio.file.Path.of(c));
        } catch (java.nio.file.InvalidPathException e) {
            return false;
        }
    }

    static boolean eArquivo(String c) {
        if (ISOLADO) return MEMORIA.containsKey(c);
        try {
            return java.nio.file.Files.isRegularFile(java.nio.file.Path.of(c));
        } catch (java.nio.file.InvalidPathException e) {
            return false;
        }
    }

    static void criarPasta(String c) {
        if (ISOLADO) {
            StringBuilder atual = new StringBuilder();
            for (String parte : pastaEmMemoria(c).split("/")) {
                if (parte.isEmpty()) continue;
                if (atual.length() > 0) atual.append('/');
                atual.append(parte);
                PASTAS.add(atual.toString());
            }
            return;
        }
        try {
            java.nio.file.Files.createDirectories(caminhoDisco(c));
        } catch (java.io.IOException e) {
            throw erroArquivo(c, motivoDisco(e));
        }
    }

    static long tamanhoArquivo(String c) {
        if (ISOLADO) {
            String t = lerArquivo(c);
            if (!t.isEmpty() && t.codePointAt(0) == MARCA_BINARIO) return t.codePointCount(0, t.length()) - 1;
            return t.getBytes(java.nio.charset.StandardCharsets.UTF_8).length;
        }
        try {
            return java.nio.file.Files.size(caminhoDisco(c));
        } catch (java.io.IOException e) {
            throw erroArquivo(c, motivoDisco(e));
        }
    }

    static void copiarArquivo(String de, String para) {
        if (ISOLADO) {
            gravarArquivo(para, lerArquivo(de), false);
            return;
        }
        java.nio.file.Path o = caminhoDisco(de);
        if (java.nio.file.Files.isDirectory(o)) throw erroArquivo(de, "o caminho é inválido");
        try {
            java.nio.file.Files.copy(o, caminhoDisco(para), java.nio.file.StandardCopyOption.REPLACE_EXISTING);
        } catch (java.io.IOException e) {
            throw erroArquivo(de, motivoDisco(e));
        }
    }

    static void moverArquivo(String de, String para) {
        if (ISOLADO) {
            String t = lerArquivo(de);
            removerArquivo(de);
            gravarArquivo(para, t, false);
            return;
        }
        try {
            java.nio.file.Files.move(caminhoDisco(de), caminhoDisco(para),
                java.nio.file.StandardCopyOption.REPLACE_EXISTING);
        } catch (java.io.IOException e) {
            throw erroArquivo(de, motivoDisco(e));
        }
    }

    static String pastaAtual() {
        return ISOLADO ? "/" : System.getProperty("user.dir");
    }

    /** As linhas de um texto como no Rust: sem a quebra, sem o `\r` do fim e sem a linha vazia do fim. */
    static List<String> linhasDe(String t) {
        List<String> r = new ArrayList<>();
        int i = 0;
        while (i < t.length()) {
            int n = t.indexOf('\n', i);
            int fim = n < 0 ? t.length() : n;
            String linha = t.substring(i, fim);
            if (n >= 0 && linha.endsWith("\r")) linha = linha.substring(0, linha.length() - 1);
            r.add(linha);
            i = n < 0 ? t.length() : n + 1;
        }
        return r;
    }

    public static String arquivos_ler(String c) {
        return lerArquivo(c);
    }

    public static List<String> arquivos_linhas(String c) {
        return linhasDe(lerArquivo(c));
    }

    public static void arquivos_escrever(String c, String t) {
        gravarArquivo(c, t, false);
    }

    public static void arquivos_acrescentar(String c, String t) {
        gravarArquivo(c, t, true);
    }

    public static boolean arquivos_existe(String c) {
        return existeArquivo(c);
    }

    public static void arquivos_remover(String c) {
        removerArquivo(c);
    }

    public static void arquivos_apagar(String c) {
        apagarCaminho(c);
    }

    public static List<String> arquivos_listar(Object... a) {
        Object p = argumento(a, 0);
        return listarPasta(p == null ? "." : textoArg(p));
    }

    /** Um arquivo aberto com `arquivos.abrir`. */
    static final class Arquivo implements Nativo {
        final String caminho;
        final char modo;
        String conteudo = "";
        int pos;
        boolean aberto = true;

        Arquivo(String caminho, char modo) {
            this.caminho = caminho;
            this.modo = modo;
        }

        public String tipoGandr() {
            return "arquivo";
        }

        @Override
        public String toString() {
            return "<arquivo \"" + caminho + "\"" + (aberto ? "" : " fechado") + ">";
        }

        ErroDeArquivo fechado() {
            return new ErroDeArquivo("o arquivo \"" + caminho + "\" já foi fechado");
        }

        void paraLer() {
            if (!aberto) throw fechado();
            if (modo != 'l') {
                throw new ErroDeArquivo("o arquivo \"" + caminho + "\" foi aberto para escrever, não para ler");
            }
        }

        void escrever(String t) {
            if (!aberto) throw fechado();
            if (modo == 'l') {
                throw new ErroDeArquivo("o arquivo \"" + caminho + "\" foi aberto para ler, não para escrever");
            }
            gravarArquivo(caminho, t, true);
        }
    }

    public static Object arquivos_abrir(Object... a) {
        String c = textoArg(argumento(a, 0));
        Object m = argumento(a, 1);
        String modo = m == null ? "l" : textoArg(m);
        char k = switch (modo) {
            case "l", "ler", "r" -> 'l';
            case "e", "escrever", "w" -> 'e';
            case "a", "acrescentar" -> 'a';
            default -> throw new ErroAritmético("modo de abertura desconhecido: " + aspas(modo));
        };
        Arquivo f = new Arquivo(c, k);
        if (k == 'l') {
            f.conteudo = lerArquivo(c);
        } else {
            gravarArquivo(c, "", k == 'a');
        }
        return f;
    }

    static Arquivo arquivoDe(Object f) {
        if (f instanceof Arquivo x) return x;
        throw new ErroDeTipo("esperava um arquivo, mas recebeu " + tipoDe(f));
    }

    public static String arquivo_lerTudo(Object f, Object... a) {
        Arquivo x = arquivoDe(f);
        x.paraLer();
        String r = x.conteudo.substring(x.pos);
        x.pos = x.conteudo.length();
        return r;
    }

    public static String arquivo_lerLinha(Object f, Object... a) {
        Arquivo x = arquivoDe(f);
        x.paraLer();
        if (x.pos >= x.conteudo.length()) return null;
        int n = x.conteudo.indexOf('\n', x.pos);
        int fim = n < 0 ? x.conteudo.length() : n;
        String linha = x.conteudo.substring(x.pos, fim);
        if (linha.endsWith("\r")) linha = linha.substring(0, linha.length() - 1);
        x.pos = n < 0 ? x.conteudo.length() : n + 1;
        return linha;
    }

    public static List<String> arquivo_linhas(Object f, Object... a) {
        Arquivo x = arquivoDe(f);
        x.paraLer();
        List<String> r = linhasDe(x.conteudo.substring(x.pos));
        x.pos = x.conteudo.length();
        return r;
    }

    public static boolean arquivo_terminou(Object f, Object... a) {
        Arquivo x = arquivoDe(f);
        x.paraLer();
        return x.pos >= x.conteudo.length();
    }

    public static void arquivo_escrever(Object f, Object... a) {
        Object v = argumento(a, 0);
        arquivoDe(f).escrever(a.length == 0 ? "" : v instanceof String s ? s : texto(v));
    }

    public static void arquivo_escreverLinha(Object f, Object... a) {
        Object v = argumento(a, 0);
        arquivoDe(f).escrever((v == null ? "" : v instanceof String s ? s : texto(v)) + "\n");
    }

    public static void arquivo_finalizar(Object f, Object... a) {
        Arquivo x = arquivoDe(f);
        x.aberto = false;
        x.conteudo = "";
    }

    public static void arquivo_fechar(Object f, Object... a) {
        arquivo_finalizar(f);
    }

    public static boolean arquivo_fechado(Object f, Object... a) {
        return !arquivoDe(f).aberto;
    }

    public static String arquivo_caminho(Object f, Object... a) {
        return arquivoDe(f).caminho;
    }

    /** Junta as partes como o `PathBuf::push` do Rust: uma parte que começa com "/" recomeça o caminho. */
    public static String arquivos_caminho(Object... partes) {
        StringBuilder p = new StringBuilder();
        for (int i = 0; i < partes.length; i++) {
            Object x = partes[i];
            if (x instanceof String t) {
                juntarCaminho(p, t);
            } else if (x instanceof List<?> l) {
                for (Object y : l) {
                    if (!(y instanceof String t)) {
                        throw new ErroDeTipo("as partes do caminho são textos, mas recebeu " + tipoDe(y));
                    }
                    juntarCaminho(p, t);
                }
            } else {
                throw new ErroDeTipo("a parte " + (i + 1) + " do caminho precisa ser texto, mas recebeu " + tipoDe(x));
            }
        }
        return p.toString();
    }

    static void juntarCaminho(StringBuilder p, String t) {
        if (t.startsWith("/")) {
            p.setLength(0);
            p.append(t);
            return;
        }
        if (p.length() > 0 && p.charAt(p.length() - 1) != '/') p.append('/');
        p.append(t);
    }

    /** Os componentes "normais" do caminho, como o `components()` do Rust (sem "." no meio nem barras repetidas). */
    static String[] partesDe(String c) {
        List<String> r = new ArrayList<>();
        String[] ps = c.split("/", -1);
        for (int i = 0; i < ps.length; i++) {
            String s = ps[i];
            if (s.isEmpty()) continue;
            if (s.equals(".") && !(i == 0 && !c.startsWith("/"))) continue;
            r.add(s);
        }
        return r.toArray(new String[0]);
    }

    /** O último componente que é um nome (não "..", "." nem a raiz), como o `file_name()` do Rust. */
    static String nomeDoArquivo(String c) {
        String[] ps = partesDe(c);
        if (ps.length == 0) return null;
        String u = ps[ps.length - 1];
        return u.equals("..") || u.equals(".") ? null : u;
    }

    public static String arquivos_nome(String c) {
        String n = nomeDoArquivo(c);
        return n == null ? "" : n;
    }

    public static String arquivos_extensão(String c) {
        String n = nomeDoArquivo(c);
        if (n == null) return "";
        int i = n.lastIndexOf('.');
        return i <= 0 ? "" : n.substring(i + 1);
    }

    public static String arquivos_semExtensão(String c) {
        String n = nomeDoArquivo(c);
        if (n == null) return "";
        int i = n.lastIndexOf('.');
        return i <= 0 ? n : n.substring(0, i);
    }

    /** A pasta, como o `parent()` do Rust: o caminho sem o último componente. */
    public static String arquivos_pasta(String c) {
        boolean raiz = c.startsWith("/");
        String[] ps = partesDe(c);
        if (ps.length == 0) return "";
        StringBuilder s = new StringBuilder(raiz ? "/" : "");
        for (int i = 0; i < ps.length - 1; i++) {
            if (i > 0) s.append('/');
            s.append(ps[i]);
        }
        return s.toString();
    }

    public static String arquivos_absoluto(String c) {
        String abs = c.startsWith("/") ? c : pastaAtual() + "/" + c;
        List<String> limpo = new ArrayList<>();
        for (String s : abs.split("/")) {
            if (s.isEmpty() || s.equals(".")) continue;
            if (s.equals("..")) {
                if (!limpo.isEmpty()) limpo.remove(limpo.size() - 1);
            } else {
                limpo.add(s);
            }
        }
        return "/" + String.join("/", limpo);
    }

    public static boolean arquivos_éPasta(String c) {
        return ePasta(c);
    }

    public static boolean arquivos_éArquivo(String c) {
        return eArquivo(c);
    }

    public static void arquivos_criarPasta(String c) {
        criarPasta(c);
    }

    public static long arquivos_tamanho(String c) {
        return tamanhoArquivo(c);
    }

    public static void arquivos_copiar(String de, String para) {
        copiarArquivo(de, para);
    }

    public static void arquivos_mover(String de, String para) {
        moverArquivo(de, para);
    }

    public static String arquivos_pastaAtual() {
        return pastaAtual();
    }

    // sistema

    public static Map<String, Object> sistema_executar(String comando, Object... a) {
        if (ISOLADO) throw bloqueado("programas externos");
        List<String> cmd = new ArrayList<>();
        cmd.add(comando);
        Object args = argumento(a, 0);
        if (args != null) {
            for (Object x : (List<?>) args) {
                if (!(x instanceof String t)) {
                    throw new ErroDeTipo("os argumentos do processo são textos, mas recebeu " + tipoDe(x));
                }
                cmd.add(t);
            }
        }
        System.out.flush();
        try {
            Process p = new ProcessBuilder(cmd).start();
            p.getOutputStream().close();
            java.util.concurrent.CompletableFuture<byte[]> erro = java.util.concurrent.CompletableFuture.supplyAsync(() -> {
                try {
                    return p.getErrorStream().readAllBytes();
                } catch (java.io.IOException e) {
                    return new byte[0];
                }
            });
            byte[] saida = p.getInputStream().readAllBytes();
            int codigo = p.waitFor();
            Map<String, Object> d = new LinkedHashMap<>();
            d.put("código", (long) codigo);
            d.put("saída", new String(saida, java.nio.charset.StandardCharsets.UTF_8));
            d.put("erro", new String(erro.join(), java.nio.charset.StandardCharsets.UTF_8));
            return d;
        } catch (java.io.IOException e) {
            String m = String.valueOf(e.getMessage());
            String motivo = m.contains("error=2,") || m.contains("No such file")
                ? "o programa não foi encontrado"
                : m.contains("error=13,") ? "sem permissão" : "erro do sistema operacional";
            throw new Erro("não consegui executar \"" + comando + "\": " + motivo);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            throw new Erro("não consegui executar \"" + comando + "\": a operação foi interrompida");
        }
    }

    public static String sistema_arquitetura() {
        String a = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        return switch (a) {
            case "amd64", "x86_64" -> "x86_64";
            case "x86", "i386", "i486", "i586", "i686" -> "x86";
            case "arm64", "aarch64" -> "aarch64";
            default -> a;
        };
    }

    /** `--nome=valor`, `--nome valor` e `--opção` (que vale "verdadeiro"); o último repetido vale. */
    static Map<String, String> argumentosNomeados() {
        Map<String, String> r = new LinkedHashMap<>();
        List<String> a = ARGUMENTOS;
        for (int i = 0; i < a.size(); i++) {
            String x = a.get(i);
            if (!x.startsWith("--") || x.length() == 2) continue;
            String s = x.substring(2);
            int igual = s.indexOf('=');
            if (igual >= 0) {
                r.put(s.substring(0, igual), s.substring(igual + 1));
            } else if (i + 1 < a.size() && !a.get(i + 1).startsWith("--")) {
                r.put(s, a.get(++i));
            } else {
                r.put(s, "verdadeiro");
            }
        }
        return r;
    }

    public static Map<String, String> sistema_argumentosNomeados() {
        return argumentosNomeados();
    }

    public static String sistema_argumento(String nome, Object... a) {
        int i = 0;
        while (i < nome.length() && nome.charAt(i) == '-') i++;
        String v = argumentosNomeados().get(nome.substring(i));
        if (v != null) return v;
        Object padrao = argumento(a, 0);
        return padrao == null ? null : textoArg(padrao);
    }

    public static Map<String, String> sistema_variáveis() {
        Map<String, String> r = new LinkedHashMap<>();
        if (ISOLADO) return r;
        List<String> nomes = new ArrayList<>(System.getenv().keySet());
        nomes.sort(Gandr::compararCodigos);
        for (String n : nomes) r.put(n, System.getenv(n));
        return r;
    }

    public static String tipoDe(Object v) {
        if (v == null) return "nulo";
        if (v instanceof Nativo n) return n.tipoGandr();
        if (v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte) return "inteiro";
        if (v instanceof Double || v instanceof Float) return "real";
        if (v instanceof String) return "texto";
        if (v instanceof Boolean) return "lógico";
        if (v instanceof Character) return "caractere";
        if (v instanceof BigInteger) return "inteiroGrande";
        if (v instanceof BigDecimal) return "decimal";
        if (v instanceof List<?>) return "vetor";
        if (v instanceof Map<?, ?>) return "dicionário";
        if (v instanceof Set<?>) return "conjunto";
        if (v instanceof Tupla) return "tupla";
        if (v instanceof Intervalo) return "intervalo";
        if (v instanceof Regex) return "regex";
        if (v instanceof Correspondência) return "correspondência";
        if (v instanceof Function<?, ?> || v instanceof Supplier<?> || v instanceof Runnable
            || v instanceof Consumer<?> || v instanceof BiFunction<?, ?, ?>) return "função";
        String n = v.getClass().getSimpleName();
        return n.isEmpty() ? "função" : n;
    }

    public static String tipoDe(long v) {
        return "inteiro";
    }

    public static String tipoDe(double v) {
        return "real";
    }

    public static String tipoDe(boolean v) {
        return "lógico";
    }

    public static String tipoDe(char v) {
        return "caractere";
    }

    // ----- erros ---------------------------------------------------------------------

    /** `erro.causa`: o erro que provocou este, ou `nulo`. */
    public static RuntimeException causa(Throwable e) {
        Throwable c = e.getCause();
        if (c == null || c instanceof RuntimeException) {
            return (RuntimeException) c;
        }
        return new Erro(c.getMessage(), c);
    }

    /** `erro.pilha`: as funções em que o erro passou, da mais interna à de fora. */
    public static String pilha(Throwable e) {
        StringBuilder sb = new StringBuilder();
        for (StackTraceElement q : e.getStackTrace()) {
            String c = q.getClassName();
            if (c.startsWith("java.") || c.startsWith("jdk.") || c.equals("Gandr")) {
                continue;
            }
            if (sb.length() > 0) {
                sb.append('\n');
            }
            sb.append("em ").append(q.getMethodName());
            if (q.getLineNumber() > 0) {
                sb.append(" (linha ").append(q.getLineNumber()).append(')');
            }
        }
        return sb.toString();
    }

    private static final java.util.regex.Pattern FORA_DOS_LIMITES =
            java.util.regex.Pattern.compile("Index (-?\\d+) out of bounds for length (\\d+)");

    /**
     * `erro.mensagem`: as exceções da própria plataforma ganham o texto que o
     * Gandr mostraria (índice fora dos limites, divisão por zero).
     */
    public static String mensagem(Throwable e) {
        String m = e.getMessage();
        if (e instanceof Erro || m == null) {
            return m == null ? e.getClass().getSimpleName() : m;
        }
        if (e instanceof IndexOutOfBoundsException) {
            java.util.regex.Matcher r = FORA_DOS_LIMITES.matcher(m);
            if (r.find()) {
                long i = Long.parseLong(r.group(1));
                long n = Long.parseLong(r.group(2));
                String faixa = n == 0
                        ? "o vetor está vazio"
                        : "o vetor tem " + n + " elemento" + (n == 1 ? "" : "s") + " (posições 0 a " + (n - 1) + ")";
                return "posição " + i + " fora dos limites: " + faixa;
            }
        }
        if (e instanceof ArithmeticException && m.contains("by zero")) {
            return "divisão por zero";
        }
        if (e instanceof ArithmeticException && m.contains("overflow")) {
            return "estouro de inteiro: o resultado não cabe em 64 bits";
        }
        return m;
    }

    /** Aleatório com semente, como `aleatório.semente(n)`. */
    public static Random sorteio = new Random();
}

/** Uma tupla do Gandr: `(1, "a")`. */
interface Tupla {
    List<Object> itens();
}

record Tupla2<A, B>(A item1, B item2) implements Tupla {
    public List<Object> itens() {
        return Arrays.asList(item1, item2);
    }
}

record Tupla3<A, B, C>(A item1, B item2, C item3) implements Tupla {
    public List<Object> itens() {
        return Arrays.asList(item1, item2, item3);
    }
}

record Tupla4<A, B, C, D>(A item1, B item2, C item3, D item4) implements Tupla {
    public List<Object> itens() {
        return Arrays.asList(item1, item2, item3, item4);
    }
}

record Tupla5<A, B, C, D, E>(A item1, B item2, C item3, D item4, E item5) implements Tupla {
    public List<Object> itens() {
        return Arrays.asList(item1, item2, item3, item4, item5);
    }
}

record Tupla6<A, B, C, D, E, F>(A item1, B item2, C item3, D item4, E item5, F item6) implements Tupla {
    public List<Object> itens() {
        return Arrays.asList(item1, item2, item3, item4, item5, item6);
    }
}

/** Funções de três e quatro parâmetros (o Java só tem até `BiFunction`). */
@FunctionalInterface
/** Um valor da biblioteca com nome de tipo do Gandr (`resposta`, `conexão`). */
interface Nativo {
    String tipoGandr();
}

interface Funcao3<A, B, C, R> {
    R apply(A a, B b, C c);
}

@FunctionalInterface
interface Funcao4<A, B, C, D, R> {
    R apply(A a, B b, C c, D d);
}

@FunctionalInterface
interface Acao3<A, B, C> {
    void accept(A a, B b, C c);
}

/** Uma variável que funções anônimas podem mudar (o Java só deixa capturar o que não muda). */
final class Ref<T> {
    public T valor;

    public Ref(T valor) {
        this.valor = valor;
    }
}

/** Tupla com mais de seis itens. */
record TuplaN(Object[] valores) implements Tupla {
    public List<Object> itens() {
        return Arrays.asList(valores);
    }

    @Override
    public String toString() {
        return Gandr.texto(this);
    }
}

/** Uma expressão regular do Gandr. */
final class Regex {
    final String padrao;
    final String opcoes;
    final java.util.regex.Pattern p;

    Regex(String padrao, String opcoes) {
        this.padrao = padrao;
        for (int k = 0; k < opcoes.length(); k++) {
            char c = opcoes.charAt(k);
            if (c != 'i' && c != 'm' && c != 's') {
                throw new ErroDeValor("expressão regular inválida: opção desconhecida `" + c + "`: as opções são i, m e s"
                    + (c == 'g' ? " (não existe `g`: use buscarTodos para achar todas as ocorrências)" : ""));
            }
        }
        // as opções sempre na mesma ordem, como o Gandr mostra
        this.opcoes = (opcoes.contains("i") ? "i" : "") + (opcoes.contains("m") ? "m" : "") + (opcoes.contains("s") ? "s" : "");
        int f = java.util.regex.Pattern.UNICODE_CHARACTER_CLASS;
        if (opcoes.contains("i")) {
            f |= java.util.regex.Pattern.CASE_INSENSITIVE | java.util.regex.Pattern.UNICODE_CASE;
        }
        if (opcoes.contains("m")) {
            f |= java.util.regex.Pattern.MULTILINE;
        }
        if (opcoes.contains("s")) {
            f |= java.util.regex.Pattern.DOTALL;
        }
        this.p = java.util.regex.Pattern.compile(padrao, f);
    }

    @Override
    public String toString() {
        return "r/" + padrao.replace("/", "\\/") + "/" + opcoes;
    }

    @Override
    public boolean equals(Object o) {
        return o instanceof Regex r && r.padrao.equals(padrao) && r.opcoes.equals(opcoes);
    }

    @Override
    public int hashCode() {
        return padrao.hashCode() * 31 + opcoes.hashCode();
    }
}

/** O que `regex.buscar` encontrou. */
final class Correspondência {
    final String texto;
    final long inicio;
    final long fim;
    final List<String> grupos = new ArrayList<>();
    final Map<String, String> nomeados = new LinkedHashMap<>();

    Correspondência(java.util.regex.Matcher m, Regex r, String alvo) {
        texto = m.group();
        // posições em grafemas, como o aluno conta as letras
        inicio = Gandr.texto_grafemas(alvo.substring(0, m.start())).size();
        fim = inicio + Gandr.texto_grafemas(texto).size();
        for (int i = 1; i <= m.groupCount(); i++) {
            grupos.add(m.group(i));
        }
        for (String n : Gandr.regex_nomes(r)) {
            nomeados.put(n, m.group(n));
        }
    }

    @Override
    public String toString() {
        return "<correspondência \"" + texto.replace("\\", "\\\\").replace("\"", "\\\"") + "\" em " + inicio + ".." + fim + ">";
    }
}

/** `1..10`, `1..=10`, `0..10 passo 2`. */
final class Intervalo implements Iterable<Long> {
    final long inicio;
    final long fim;
    final long passo;
    final boolean inclusivo;

    @Override
    public boolean equals(Object o) {
        return o instanceof Intervalo i && i.inicio == inicio && i.fim == fim && i.passo == passo
                && i.inclusivo == inclusivo;
    }

    @Override
    public int hashCode() {
        return Objects.hash(inicio, fim, passo, inclusivo);
    }

    Intervalo(long inicio, long fim, boolean inclusivo, long passo) {
        if (passo == 0) {
            throw new ErroDeValor("o passo de um intervalo não pode ser zero");
        }
        this.inicio = inicio;
        this.fim = fim;
        this.inclusivo = inclusivo;
        this.passo = passo;
    }

    static Intervalo de(long inicio, long fim) {
        return new Intervalo(inicio, fim, false, 1);
    }

    static Intervalo ate(long inicio, long fim) {
        return new Intervalo(inicio, fim, true, 1);
    }

    boolean contém(long x) {
        boolean dentro = passo > 0
                ? x >= inicio && (inclusivo ? x <= fim : x < fim)
                : x <= inicio && (inclusivo ? x >= fim : x > fim);
        return dentro && (x - inicio) % passo == 0;
    }

    long tamanho() {
        long n = 0;
        for (long ignored : this) {
            n++;
        }
        return n;
    }

    List<Long> paraVetor() {
        List<Long> r = new ArrayList<>();
        for (long x : this) {
            r.add(x);
        }
        return r;
    }

    @Override
    public Iterator<Long> iterator() {
        return new Iterator<>() {
            long atual = inicio;

            @Override
            public boolean hasNext() {
                if (passo > 0) {
                    return inclusivo ? atual <= fim : atual < fim;
                }
                return inclusivo ? atual >= fim : atual > fim;
            }

            @Override
            public Long next() {
                long v = atual;
                atual += passo;
                return v;
            }
        };
    }

    @Override
    public String toString() {
        return inicio + (inclusivo ? "..=" : "..") + fim + (passo != 1 ? " passo " + passo : "");
    }
}

/** O `Iterador<T>` do Gandr: `temPróximo()` e `próximo()`; serve no `for`. */
interface Iterador<T> extends Iterator<T>, Iterable<T> {
    boolean temPróximo();

    T próximo();

    @Override
    default boolean hasNext() {
        return temPróximo();
    }

    @Override
    default T next() {
        if (!temPróximo()) {
            throw new NoSuchElementException();
        }
        return próximo();
    }

    @Override
    default Iterator<T> iterator() {
        return this;
    }
}

/** O `Iterável<T>` do Gandr: `iterador()` devolve um iterador novo a cada laço. */
interface Iterável<T> extends Iterable<T> {
    Iterador<T> iterador();

    @Override
    default Iterator<T> iterator() {
        return iterador();
    }
}

/** Erros com os nomes do Gandr. */
class Erro extends RuntimeException {
    public final String mensagem;

    public Erro(String mensagem, Throwable causa) {
        super(mensagem, causa);
        this.mensagem = mensagem;
    }

    public Erro(String mensagem) {
        this(mensagem, null);
    }

    public Erro() {
        this("");
    }

    @Override
    public String toString() {
        String nome = getClass().getSimpleName();
        return mensagem == null || mensagem.isEmpty() ? nome : nome + ": " + mensagem;
    }
}

class ErroDeValor extends Erro {
    public ErroDeValor(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeValor(String mensagem) {
        super(mensagem);
    }

    public ErroDeValor() {
        super();
    }
}

class ErroDeTipo extends Erro {
    public ErroDeTipo(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeTipo(String mensagem) {
        super(mensagem);
    }

    public ErroDeTipo() {
        super();
    }
}

class ErroDeÍndice extends Erro {
    public ErroDeÍndice(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeÍndice(String mensagem) {
        super(mensagem);
    }

    public ErroDeÍndice() {
        super();
    }
}

class ErroDeChave extends Erro {
    public ErroDeChave(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeChave(String mensagem) {
        super(mensagem);
    }

    public ErroDeChave() {
        super();
    }
}

class ErroDeConversão extends Erro {
    public ErroDeConversão(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeConversão(String mensagem) {
        super(mensagem);
    }

    public ErroDeConversão() {
        super();
    }
}

class ErroAritmético extends Erro {
    public ErroAritmético(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroAritmético(String mensagem) {
        super(mensagem);
    }

    public ErroAritmético() {
        super();
    }
}

class ErroDeNulo extends Erro {
    public ErroDeNulo(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeNulo(String mensagem) {
        super(mensagem);
    }

    public ErroDeNulo() {
        super();
    }
}

class ErroDeArquivo extends Erro {
    public ErroDeArquivo(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeArquivo(String mensagem) {
        super(mensagem);
    }

    public ErroDeArquivo() {
        super();
    }
}

class ErroDeAsserção extends Erro {
    public ErroDeAsserção(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeAsserção(String mensagem) {
        super(mensagem);
    }

    public ErroDeAsserção() {
        super();
    }
}

class ErroNãoImplementado extends Erro {
    public ErroNãoImplementado(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroNãoImplementado(String mensagem) {
        super(mensagem);
    }

    public ErroNãoImplementado() {
        super();
    }
}
