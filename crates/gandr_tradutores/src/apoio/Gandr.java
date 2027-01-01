// Apoio da tradução do Gandr para Java (Java 17 ou mais novo).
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
import java.math.MathContext;
import java.math.RoundingMode;
import java.nio.charset.StandardCharsets;
import java.text.Normalizer;
import java.util.*;
import java.util.function.*;
import java.util.stream.Collectors;
import java.util.concurrent.SynchronousQueue;

public final class Gandr {
    /** O nome de uma classe como no Gandr: a aninhada leva o nome da de fora (Mapa.Ponto). */
    static String nomeDe(Class<?> k) {
        String n = k.getSimpleName();
        Class<?> fora = k.getEnclosingClass();
        if (fora != null && fora.isSealed() && fora.isAssignableFrom(k)) {
            return n; // variante de enumeração: só o nome dela (Circulo)
        }
        for (Class<?> f = fora; f != null && f.getEnclosingClass() != null; f = f.getEnclosingClass()) {
            n = f.getSimpleName() + "." + n;
        }
        return n;
    }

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
        BigDecimal d = curto(r);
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

    /**
     * O decimal com menos algarismos que dá o mesmo número. Antes do Java 19, o
     * `Double.toString` às vezes escreve um algarismo a mais (5e22 sai 4.9999999999999996E22).
     */
    private static BigDecimal curto(double r) {
        BigDecimal d = new BigDecimal(Double.toString(r)).stripTrailingZeros();
        for (int n = 15; n <= 16 && d.precision() > n; n++) {
            BigDecimal menor = new BigDecimal(r).round(new MathContext(n, RoundingMode.HALF_EVEN)).stripTrailingZeros();
            if (menor.doubleValue() == r) return menor;
        }
        return d;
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
            return nomeDe(v.getClass()) + "(...)";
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
            if (v instanceof Throwable t) {
                return erroDoGandr(t).toString();
            }
            if (temParaTexto(v)) {
                return v.toString();
            }
            if (v instanceof Record r) {
                RecordComponent[] cs = r.getClass().getRecordComponents();
                if (cs.length == 0 && r.getClass().getInterfaces().length > 0) {
                    return nomeDe(r.getClass());
                }
                StringJoiner j = new StringJoiner(", ", nomeDe(r.getClass()) + "(", ")");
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
            if (ehFuncao(v)) return "<função anônima>";
            Long n = NUMEROS.computeIfAbsent(v, k -> (long) NUMEROS.size() + 1);
            return "<" + nomeDe(v.getClass()) + " #" + n + ">";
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

    /**
     * Se `x`, sem sinal, cai no meio entre dois números de `casas` casas, como 6.25 com uma. Valem
     * 15 algarismos, como nas planilhas: a média de 2.3 e 2.4 é 2.3499999999999996 na base 2, e
     * 2.35 na conta do papel.
     */
    private static boolean noMeio(double x, int casas) {
        BigDecimal d = new BigDecimal(x).round(new MathContext(15, RoundingMode.HALF_EVEN));
        if (d.precision() - d.scale() + casas > 14) {
            d = curto(x);
        }
        d = d.stripTrailingZeros();
        return d.scale() == casas + 1 && d.unscaledValue().mod(BigInteger.TEN).intValue() == 5;
    }

    /** `x` com `casas` casas e ponto. O 5 sobe, como na conta do papel: 6.25 dá 6.3. */
    static String casasFixas(double x, int casas) {
        if (!Double.isFinite(x)) {
            return texto(x);
        }
        double m = Math.abs(x);
        RoundingMode modo = noMeio(m, casas) ? RoundingMode.UP : RoundingMode.HALF_EVEN;
        String s = new BigDecimal(m).setScale(casas, modo).toPlainString();
        return x < 0 || 1 / x < 0 ? "-" + s : s;
    }

    /** `${x:.2}`: o número com `n` casas e vírgula decimal. */
    public static String casas(double x, long n) {
        return casasFixas(x, (int) n).replace('.', ',');
    }

    /** `formatar(x)`, `formatar(x, casas: 2)`, `formatar(x, 2, largura: 8)`. */
    public static String formatar(double x) {
        return texto(x).replace('.', ',');
    }

    public static String formatar(double x, Long casas) {
        return casas == null ? formatar(x) : casas(x, Math.max(0, Math.min(20, casas)));
    }

    public static String formatar(double x, Long casas, Long largura) {
        String s = formatar(x, casas);
        return largura != null && s.length() < largura ? " ".repeat((int) (largura - s.length())) + s : s;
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
            throw new ErroDeConversao("não dá para converter " + aspas(t) + " em inteiro");
        }
        return n;
    }

    /** `inteiro(real)`: corta a parte fracionária. */
    public static long inteiro(double x) {
        return paraInteiro(cortado(x), "inteiro()");
    }

    /** O real `x`, já sem a parte fracionária, como inteiro de 64 bits. */
    static long paraInteiro(double x, String oQue) {
        if (!(x >= -0x1p63 && x < 0x1p63)) {
            throw new ErroDeConversao(oQue + ": " + texto(x) + " não cabe num inteiro");
        }
        return (long) x;
    }

    /** `x` sem a parte fracionária, ainda como real. */
    static double cortado(double x) {
        return x < 0 ? Math.ceil(x) : Math.floor(x);
    }

    public static long inteiro(char c) {
        if (!Character.isDigit(c)) {
            throw new ErroDeConversao("o caractere `" + c + "` não é um dígito");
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
            throw new ErroDeConversao("não dá para converter " + aspas(t) + " em real");
        }
        return x;
    }

    public static Double realDe(String t) {
        return lerReal(t);
    }

    public static boolean logico(String v) {
        if (v == null) {
            throw new ErroDeNulo("lógico() de um valor nulo");
        }
        String t = java.text.Normalizer.normalize(v.strip(), java.text.Normalizer.Form.NFD)
                .replaceAll("\\p{Mn}", "").toLowerCase(Locale.ROOT);
        return switch (t) {
            case "verdadeiro", "sim", "v" -> true;
            case "falso", "nao", "f" -> false;
            default -> throw new ErroDeConversao("não dá para converter " + aspas(v) + " em lógico");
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
            throw new ErroAritmetico("estouro: " + v + " não cabe em " + tipo + " (" + f[0] + " a " + f[1] + ")");
        }
        return v;
    }

    public static double faixa(String tipo, double v) {
        if (tipo.equals("float") && Double.isFinite(v) && Math.abs(v) > 3.4028234663852886e38) {
            throw new ErroAritmetico("estouro: " + texto(v) + " não cabe em float (até cerca de 3.4e38)");
        }
        return v;
    }

    /** A conferência de um valor sem tipo no programa. */
    public static Object faixa(String tipo, Object v) {
        if (v instanceof Long n) return faixa(tipo, n.longValue());
        if (v instanceof Double x) return faixa(tipo, x.doubleValue());
        return v;
    }

    // ----- números -------------------------------------------------------------------

    /** `base ** expoente` entre inteiros. */
    public static long potencia(long base, long expoente) {
        if (expoente < 0) {
            throw new ErroAritmetico("expoente negativo em potência de inteiros");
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

    /** `arredondar(x)`: o 5 sobe, para longe do zero (2.5 dá 3.0). */
    public static double arredondar(double x) {
        return arredondarCasas(x, 0);
    }

    /** `arredondar(x, casas)`; sem as casas (nulo), vai para o inteiro. */
    public static double arredondar(double x, Long casas) {
        return arredondarCasas(x, casas == null ? 0 : casas);
    }

    private static double arredondarCasas(double x, long casas) {
        if (!Double.isFinite(x)) {
            return x;
        }
        if (casas >= 0) {
            return Double.parseDouble(casasFixas(x, (int) Math.min(15, casas)));
        }
        double f = Math.pow(10.0, Math.max(-15, casas));
        double y = x * f;
        y = Math.floor(Math.abs(y) + 0.5) * (y >= 0 ? 1 : -1);
        return y / f;
    }

    public static double raiz(double x) {
        if (x < 0) {
            throw new ErroAritmetico("raiz de número negativo: " + texto(x));
        }
        return Math.sqrt(x);
    }

    /** `a % b` entre reais (o resto tem o sinal de `a`). */
    public static double resto(double a, double b) {
        if (b == 0) {
            throw new ErroAritmetico("divisão por zero");
        }
        return a % b;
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

    /** `v[i]`, com a mesma conferência de limites do Gandr. */
    public static <T> T em(List<T> v, long i) {
        return v.get(posicao(v.size(), i));
    }

    static int posicao(int tamanho, long i) {
        return posicao(tamanho, i, "vetor");
    }

    static int posicao(int tamanho, long i, String oQue) {
        if (i < 0 || i >= tamanho) {
            throw fora(i, tamanho, oQue);
        }
        return (int) i;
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
        if (alvo instanceof Tabela t) {
            t.guardar(chave, valor);
            return;
        }
        if (alvo instanceof Map<?, ?> m) {
            ((Map<Object, Object>) m).put(comoChave(chave), valor);
            return;
        }
        if (alvo instanceof List<?> l && chave instanceof Long n) {
            ((List<Object>) l).set(posicao(l.size(), n), valor);
            return;
        }
        if (temOperador(alvo, "definirNoIndice", 2)) {
            chamar(alvo, "definirNoIndice", alvo.getClass(), chave, valor);
            return;
        }
        if (alvo instanceof String) throw new ErroDeTipo("textos não podem ser alterados por posição");
        throw new ErroDeTipo("não dá para guardar com [ ] em " + nomeTipo(alvo));
    }

    /** `x[i]` num valor sem tipo conhecido: vetor, dicionário, texto ou tupla. */
    @SuppressWarnings("unchecked")
    public static Object emValor(Object alvo, Object chave) {
        if (alvo instanceof Tabela t) return t.indice(chave);
        if (alvo instanceof Serie t) return t.indice(chave);
        if (alvo instanceof Map<?, ?> m) return em((Map<Object, Object>) m, comoChave(chave));
        if (alvo instanceof List<?> l && chave instanceof Long n) return l.get(posicao(l.size(), n));
        if (alvo instanceof String t && chave instanceof Long n) return em(t, n);
        if (temOperador(alvo, "noIndice", 1)) return chamar(alvo, "noIndice", alvo.getClass(), chave);
        if (alvo == null) throw new ErroDeNulo("acesso com [ ] num valor nulo");
        throw new ErroDeTipo("não dá para acessar " + nomeTipo(alvo) + " com um índice " + nomeTipo(chave));
    }

    /** A posição num vetor, quando o programa não diz o tipo dela. */
    public static int indice(Object i) {
        if (!(i instanceof Long n)) throw new ErroDeTipo("não dá para acessar vetor com um índice " + nomeTipo(i));
        return n < Integer.MIN_VALUE || n > Integer.MAX_VALUE ? -1 : n.intValue();
    }

    /** `x em colecao` com um dos lados sem tipo no programa. */
    public static boolean contem(Object colecao, Object x) {
        if (colecao instanceof Map<?, ?> m) return m.containsKey(x);
        if (colecao instanceof Set<?> c) return c.contains(x);
        if (colecao instanceof List<?> l) return l.stream().anyMatch(y -> igual(y, x));
        if (colecao instanceof Tupla t) return t.itens().stream().anyMatch(y -> igual(y, x));
        if (colecao instanceof Intervalo i) return x instanceof Long n && i.contem(n);
        if (colecao instanceof String t) {
            if (x instanceof String || x instanceof Character) return t.contains(x.toString());
            throw new ErroDeTipo("não dá para procurar " + nomeTipo(x) + " dentro de texto");
        }
        throw new ErroDeTipo("`em` procura em coleções, não em " + nomeTipo(colecao));
    }

    /** `caso a..b` com um valor sem tipo no programa: o que não tem ordem com os limites não casa. */
    public static boolean entre(Object v, Object a, Object b, boolean inclusivo) {
        try {
            int fim = compararValores(v, b, Gandr::nomeTipo);
            return compararValores(v, a, Gandr::nomeTipo) >= 0 && (inclusivo ? fim <= 0 : fim < 0);
        } catch (ErroDeTipo e) {
            return false;
        }
    }

    /** `v[i:j:p]` com a coleção ou um limite sem tipo no programa. */
    public static Object fatiaAberta(Object v, Object inicio, Object fim) {
        return fatiaAberta(v, inicio, fim, null);
    }

    public static Object fatiaAberta(Object v, Object inicio, Object fim, Object passo) {
        Long a = daFatia(inicio, "início"), b = daFatia(fim, "fim"), p = daFatia(passo, "passo");
        if (v instanceof List<?> l) return fatia(l, a, b, p);
        if (v instanceof String t) return fatia(t, a, b, p);
        if (v instanceof Tupla t) return fatia(t, a, b, p);
        if (v == null) throw new ErroDeNulo("fatia de um valor nulo");
        throw new ErroDeTipo(nomeTipo(v) + " não pode ser fatiado com [i:j]");
    }

    private static Long daFatia(Object v, String parte) {
        if (v == null || v instanceof Long) return (Long) v;
        throw new ErroDeTipo("o " + parte + " da fatia precisa ser inteiro, mas é " + nomeTipo(v));
    }

    /** `t[i]`: o caractere na posição `i`, contando letras como o aluno vê. */
    public static char em(String t, long i) {
        if (simples(t)) {
            return t.charAt(posicao(t.length(), i, "texto"));
        }
        List<String> g = graf(t);
        return umChar(g.get(posicao(g.size(), i, "texto")));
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
        if (o instanceof Tabela t) return (Iterable<Object>) (Iterable<?>) tabela_registros(t);
        if (o instanceof Serie t) return new ArrayList<>(t.vals);
        if (o instanceof Map<?, ?> m) return (Iterable<Object>) (Iterable<?>) new ArrayList<>(m.keySet());
        if (o instanceof List<?> l) return (Iterable<Object>) (Iterable<?>) vivo(l);
        if (o instanceof Set<?> c) return new ArrayList<>(c);
        if (o instanceof Iterable<?> i) return (Iterable<Object>) i;
        if (o instanceof String t) return new ArrayList<>(caracteres(t));
        if (o instanceof Tupla t) return t.itens();
        throw new ErroDeTipo("não dá para percorrer " + nomeTipo(o) + " com `para cada`");
    }

    /** `para cada (k, v) em x` num valor sem tipo no programa: num dicionário, os pares. */
    public static Iterable<Object> iteravelPares(Object o) {
        return o instanceof Map<?, ?> m ? (Iterable<Object>) (Iterable<?>) pares(m) : iteravel(o);
    }

    /** O vetor percorrido por posição: o laço pode acrescentar e tirar itens dele. */
    public static <T> Iterable<T> vivo(List<T> v) {
        return () -> new Iterator<T>() {
            private int i = 0;

            public boolean hasNext() {
                return i < v.size();
            }

            public T next() {
                return v.get(i++);
            }
        };
    }

    /** `para i de a ate b passo p`, com a conferência dos limites. */
    public static Intervalo deAte(Object inicio, Object fim, Object passo) {
        long a = doPara(inicio, "início"), b = doPara(fim, "fim");
        return new Intervalo(a, b, true, passoDoPara(doPara(passo, "passo")));
    }

    private static long doPara(Object v, String parte) {
        if (v instanceof Long n) return n;
        throw new ErroDeTipo("o " + parte + " do `para` precisa ser inteiro, mas é " + nomeTipo(v));
    }

    /** O passo de um `para`, que não pode ser zero. */
    public static long passoDoPara(long passo) {
        if (passo == 0) throw new ErroAritmetico("o passo do `para` é zero");
        return passo;
    }

    /** O passo de um intervalo, que não pode ser zero. */
    public static long passoDoIntervalo(long passo) {
        if (passo == 0) throw new ErroAritmetico("passo zero no intervalo");
        return passo;
    }

    /** `a..b` com valores sem tipo no programa. */
    public static Intervalo intervalo(Object a, Object b, boolean inclusivo) {
        if (a instanceof Long x && b instanceof Long y) return new Intervalo(x, y, inclusivo, 1);
        throw new ErroDeTipo("intervalos são de inteiros, não de " + nomeTipo(a) + " e " + nomeTipo(b));
    }

    public static Intervalo intervalo(Object a, Object b, boolean inclusivo, Object passo) {
        if (a instanceof Long x && b instanceof Long y && passo instanceof Long p) {
            return new Intervalo(x, y, inclusivo, p);
        }
        throw new ErroDeTipo("intervalos com passo são de inteiros, não de " + nomeTipo(a) + ", " + nomeTipo(b)
                + " e " + nomeTipo(passo));
    }

    /** O mesmo que `iteravel`, como fluxo. */
    public static java.util.stream.Stream<Object> fluxo(Object o) {
        return java.util.stream.StreamSupport.stream(iteravel(o).spliterator(), false);
    }

    /** `v[i:j:p]`: as posições que a fatia com passo visita, na ordem. */
    static int[] posicoesFatia(int n, Long inicio, Long fim, Long passo) {
        long p = passo == null ? 1 : passo;
        if (p == 0) {
            throw new ErroAritmetico("passo zero na fatia");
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
    public static <T> T maximo(Collection<T> v) {
        return extremo(v, true);
    }

    private static <T> T extremo(Collection<T> v, boolean maior) {
        if (v.isEmpty()) {
            throw vazia(maior ? "maximo" : "minimo");
        }
        Iterator<T> it = v.iterator();
        T melhor = it.next();
        while (it.hasNext()) {
            T x = it.next();
            int o = ORDEM.compare(x, melhor);
            if (maior ? o > 0 : o < 0) {
                melhor = x;
            }
        }
        return melhor;
    }

    static Erro vazia(String oQue) {
        return new Erro(oQue + ": a coleção está vazia");
    }

    static ErroDeTipo errado(String oQue, Object v) {
        return new ErroDeTipo(oQue + ", mas recebeu " + nomeTipo(v));
    }

    public static <T> T minimo(Collection<T> v) {
        return extremo(v, false);
    }

    /** O vetor ao contrário, sem mudar o original. */
    public static <T> List<T> invertido(List<T> v) {
        List<T> r = new ArrayList<>(v);
        Collections.reverse(r);
        return r;
    }

    /** O vetor em ordem, sem mudar o original. */
    public static <T> List<T> ordenado(Collection<T> v) {
        List<T> r = new ArrayList<>(v);
        r.sort(ORDEM);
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
    /** `v.removerÚltimo()`. */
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

    /** A soma de um vetor sem tipo no programa (inteiros, reais, grandes, decimais). */
    public static Object somar(Object v) {
        if (!(v instanceof List<?> l)) throw errado("esperava vetor", v);
        Object s = 0L;
        for (Object x : l) {
            if (!(x instanceof Number)) throw errado("somar precisa de números", x);
            s = s instanceof Long a && x instanceof Long b ? Math.addExact(a, b) : operar("+", s, x);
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
        if (n < 0) {
            throw new ErroAritmetico("tamanho negativo para vetor: " + n);
        }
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
            throw new ErroAritmetico("contar: o texto a procurar está vazio");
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
        return compararValores(a, b, Gandr::nomeTipo);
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
            throw new ErroDeAssercao("asserção falhou");
        }
    }

    public static void afirmar(boolean cond, String mensagem) {
        if (!cond) {
            throw new ErroDeAssercao("asserção falhou: " + mensagem);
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
        if (v == null) {
            throw new ErroDeNulo("inteiro() de um valor nulo");
        }
        if (v instanceof BigDecimal d) {
            return inteiro(d);
        }
        if (v instanceof Double || v instanceof Float) {
            return inteiro(((Number) v).doubleValue());
        }
        if (v instanceof BigInteger n) {
            return inteiro(new BigDecimal(n));
        }
        if (v instanceof Number n) {
            return n.longValue();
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
        throw errado("inteiro() converte números, textos, caracteres e lógicos", v);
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
        if (v == null) {
            throw new ErroDeNulo("real() de um valor nulo");
        }
        if (v instanceof Number n) {
            return n.doubleValue();
        }
        if (v instanceof String s) {
            return real(s);
        }
        throw errado("real() converte números e textos", v);
    }

    public static char caractere(long codigo) {
        if (codigo < 0 || codigo > 0x10FFFF || (codigo >= 0xD800 && codigo <= 0xDFFF)) {
            throw new ErroDeConversao(codigo + " não é um código de caractere válido");
        }
        return umChar(Character.toString((int) codigo));
    }

    public static boolean logico(Object v) {
        if (v == null) {
            throw new ErroDeNulo("lógico() de um valor nulo");
        }
        if (v instanceof Boolean b) {
            return b;
        }
        if (v instanceof String s) {
            return logico(s);
        }
        if (v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte) {
            return ((Number) v).longValue() != 0;
        }
        throw errado("lógico() converte lógicos, inteiros e textos", v);
    }

    public static long longo(Object v) {
        return inteiro(v);
    }

    public static double numero(Object v) {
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
                throw new ErroDeConversao(texto(x) + " não vira decimal");
            }
            BigDecimal d = curto(x);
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
            throw new ErroDeConversao("não dá para converter " + aspas(texto) + " em decimal");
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
            throw new ErroAritmetico("divisão por zero");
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
            throw new ErroAritmetico("divisão por zero");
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
            throw new ErroAritmetico("estouro: o número não cabe em inteiro");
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

    // números e coleções
    @SafeVarargs
    public static <T> T maximo(T primeiro, T... resto) {
        // um vetor sem tipo no programa: o extremo é o dos itens dele
        if (resto.length == 0 && primeiro instanceof List<?> l) return (T) extremo(l, true);
        List<T> v = new ArrayList<>();
        v.add(primeiro);
        Collections.addAll(v, resto);
        return extremo(v, true);
    }

    @SafeVarargs
    public static <T> T minimo(T primeiro, T... resto) {
        // um vetor sem tipo no programa: o extremo é o dos itens dele
        if (resto.length == 0 && primeiro instanceof List<?> l) return (T) extremo(l, false);
        List<T> v = new ArrayList<>();
        v.add(primeiro);
        Collections.addAll(v, resto);
        return extremo(v, false);
    }

    public static double maximo(double a, double b) {
        return Math.max(a, b);
    }

    public static double minimo(double a, double b) {
        return Math.min(a, b);
    }

    public static long maximo(long a, long b) {
        return Math.max(a, b);
    }

    public static long minimo(long a, long b) {
        return Math.min(a, b);
    }

    public static Object absoluto(Object x) {
        if (x == null) throw new ErroDeNulo("absoluto de um valor nulo");
        if (x instanceof Long n) return Math.abs(n);
        if (x instanceof Double d) return Math.abs(d);
        if (x instanceof BigInteger n) return n.abs();
        if (x instanceof BigDecimal d) return absoluto(d);
        throw errado("absoluto precisa de número", x);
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
        if (v == null) throw new ErroDeNulo("tamanho de um valor nulo");
        throw new ErroDeTipo("tamanho mede textos e coleções, mas recebeu " + nomeTipo(v));
    }

    public static Intervalo intervalo(long inicio, long fim) {
        return new Intervalo(inicio, fim, false, 1);
    }

    public static <T> Set<T> conjunto(Collection<T> v) {
        Set<T> c = new LinkedHashSet<>();
        for (T x : v) {
            conjunto_adicionar(c, x);
        }
        return c;
    }

    public static <T> Set<T> conjunto() {
        return new LinkedHashSet<>();
    }

    public static <K, V> Map<K, V> dicionario() {
        return new LinkedHashMap<>();
    }

    public static <K, V> Map<K, V> dicionario(Collection<Tupla2<K, V>> pares) {
        Map<K, V> d = new LinkedHashMap<>();
        for (Tupla2<K, V> t : pares) {
            d.put(t.item1(), t.item2());
        }
        return d;
    }

    /** Compara dois valores como o Gandr; o que não tem ordem é erro. */
    private static final Comparator<Object> ORDEM = (a, b) -> compararValores(a, b, Gandr::tipoDe);

    @SuppressWarnings("unchecked")
    private static int compararValores(Object a, Object b, Function<Object, String> nome) {
        if (a instanceof Number x && b instanceof Number y) {
            if (x instanceof Double || x instanceof Float || y instanceof Double || y instanceof Float) {
                double p = x.doubleValue(), q = y.doubleValue();
                return p == q ? 0 : Double.compare(p, q);
            }
            if (x instanceof Long && y instanceof Long) {
                return Long.compare(x.longValue(), y.longValue());
            }
            return new BigDecimal(x.toString()).compareTo(new BigDecimal(y.toString()));
        }
        if (a instanceof Tupla x && b instanceof Tupla y) {
            List<Object> u = tupla_paraVetor(x);
            List<Object> w = tupla_paraVetor(y);
            for (int i = 0; i < Math.min(u.size(), w.size()); i++) {
                int c;
                try {
                    c = compararValores(u.get(i), w.get(i), nome);
                } catch (ErroDeTipo e) {
                    throw semOrdem(a, b, nome);
                }
                if (c != 0) {
                    return c;
                }
            }
            return Integer.compare(u.size(), w.size());
        }
        boolean simples = a instanceof String || a instanceof Character || a instanceof Boolean;
        if (a instanceof Comparable<?> c && !(a instanceof Enum<?>) && !(a instanceof Number) && b != null
                && (!simples || a.getClass() == b.getClass())) {
            return ((Comparable<Object>) c).compareTo(b);
        }
        throw semOrdem(a, b, nome);
    }

    private static ErroDeTipo semOrdem(Object a, Object b, Function<Object, String> nome) {
        return new ErroDeTipo("não dá para comparar " + nome.apply(a) + " com " + nome.apply(b));
    }

    public static <T> List<T> ordenado(Collection<T> v, Function<? super T, ?> chave) {
        List<T> r = new ArrayList<>(v);
        r.sort((a, b) -> ORDEM.compare(chave.apply(a), chave.apply(b)));
        return r;
    }

    /** `máximo(v, chave: f)` e `mínimo(v, chave: f)`: o primeiro com a maior (ou menor) chave. */
    public static <T> T maximo(Collection<T> v, Function<? super T, ?> chave) {
        return extremoPorChave(v, chave, true);
    }

    public static <T> T minimo(Collection<T> v, Function<? super T, ?> chave) {
        return extremoPorChave(v, chave, false);
    }

    static <T> T extremoPorChave(Collection<T> v, Function<? super T, ?> chave, boolean maior) {
        if (v.isEmpty()) {
            throw vazia(maior ? "maximo" : "minimo");
        }
        Iterator<T> it = v.iterator();
        T melhor = it.next();
        Object km = chave.apply(melhor);
        while (it.hasNext()) {
            T x = it.next();
            Object k = chave.apply(x);
            int o = ORDEM.compare(k, km);
            if (maior ? o > 0 : o < 0) {
                melhor = x;
                km = k;
            }
        }
        return melhor;
    }

    public static <T> List<T> ordenar(List<T> v) {
        v.sort(ORDEM);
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

    public static <T> boolean todosEmCondicao(Collection<T> v, Function<? super T, Boolean> f) {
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

    public static <T> T primeiroEmCondicao(Collection<T> v, Function<? super T, Boolean> f) {
        return encontrar(v, f);
    }

    public static <T> Long encontrarIndice(List<T> v, Function<? super T, Boolean> f) {
        for (int i = 0; i < v.size(); i++) {
            if (f.apply(v.get(i))) {
                return (long) i;
            }
        }
        return null;
    }

    public static <T> T encontrarUltimo(List<T> v, Function<? super T, Boolean> f) {
        for (int i = v.size() - 1; i >= 0; i--) {
            if (f.apply(v.get(i))) {
                return v.get(i);
            }
        }
        return null;
    }

    public static <T> Long encontrarUltimoIndice(List<T> v, Function<? super T, Boolean> f) {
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

    /** `inverter((1, "a"))`: a tupla com os itens na ordem contrária. */
    public static Tupla inverter(Tupla t) {
        List<Object> r = new ArrayList<>(t.itens());
        Collections.reverse(r);
        return tupla(r);
    }

    public static <T> List<T> inverter(List<T> v) {
        return invertido(v);
    }

    public static <T> boolean incluido(Collection<T> v, T item) {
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
    public static long aleatorio_inteiro(long min, long max) {
        if (min > max) {
            throw new ErroAritmetico("sorteio entre " + min + " e " + max + ": o mínimo é maior que o máximo");
        }
        return min + (long) Math.floor(sorteio.nextDouble() * (max - min + 1));
    }

    public static double aleatorio_real() {
        return sorteio.nextDouble();
    }

    public static <T> T aleatorio_escolher(List<T> v) {
        if (v.isEmpty()) {
            throw vazia("aleatorio.escolher");
        }
        return v.get((int) aleatorio_inteiro(0, v.size() - 1));
    }

    public static void aleatorio_semente(long s) {
        sorteio = new Random(s);
    }

    public static <T> void aleatorio_embaralhar(List<T> v) {
        Collections.shuffle(v, sorteio);
    }

    public static <T> List<T> aleatorio_amostra(List<T> v, long k) {
        if (k < 0 || k > v.size()) {
            throw new ErroAritmetico("amostra de " + k + " elementos de um vetor com " + v.size());
        }
        List<T> c = new ArrayList<>(v);
        Collections.shuffle(c, sorteio);
        return new ArrayList<>(c.subList(0, (int) k));
    }

    public static long aleatorioEntre(long min, long max) {
        return aleatorio_inteiro(min, max);
    }

    // matemática
    public static double matematica_log(double x) {
        return existe(Math.log(x), "log");
    }

    public static double matematica_log2(double x) {
        return existe(Math.log(x) / Math.log(2), "log2");
    }

    public static long matematica_piso(double x) {
        return (long) Math.floor(x);
    }

    public static long matematica_teto(double x) {
        return (long) Math.ceil(x);
    }

    public static double matematica_arredondar(double x) {
        return arredondar(x);
    }

    public static double matematica_arredondar(double x, Long casas) {
        return arredondar(x, casas);
    }

    public static double matematica_radianos(double g) {
        return Math.toRadians(g);
    }

    public static double matematica_graus(double r) {
        return Math.toDegrees(r);
    }

    public static long matematica_mdc(long a, long b) {
        a = Math.abs(a);
        b = Math.abs(b);
        while (b != 0) {
            long t = a % b;
            a = b;
            b = t;
        }
        return a;
    }

    public static long matematica_mmc(long a, long b) {
        if (a == 0 || b == 0) {
            return 0;
        }
        return Math.abs(a / matematica_mdc(a, b) * b);
    }

    public static long matematica_fatorial(long n) {
        if (n < 0) {
            throw new ErroAritmetico("fatorial de número negativo");
        }
        long r = 1;
        for (long i = 2; i <= n; i++) {
            r = Math.multiplyExact(r, i);
        }
        return r;
    }

    public static long matematica_combinacao(long n, long k) {
        if (n < 0 || k < 0) {
            throw new ErroAritmetico("combinação(" + n + ", " + k + "): os números não podem ser negativos");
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

    public static long matematica_arranjo(long n, long k) {
        if (n < 0 || k < 0) {
            throw new ErroAritmetico("arranjo(" + n + ", " + k + "): os números não podem ser negativos");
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

    public static long matematica_permutacao(long n) {
        return matematica_arranjo(n, n);
    }

    public static <T> List<List<T>> matematica_combinacoes(List<T> v, long k) {
        if (k < 0) {
            throw new ErroAritmetico("combinações de " + k + " elementos: o tamanho não pode ser negativo");
        }
        long total = k > v.size() ? 0 : matematica_combinacao(v.size(), k);
        if (total > 1_000_000) {
            throw new ErroAritmetico("seriam " + total + " combinações; o limite é 1000000");
        }
        List<List<T>> r = new ArrayList<>();
        if (total > 0) {
            combinar(v, (int) k, 0, new ArrayList<>(), r);
        }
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

    public static <T> List<List<T>> matematica_permutacoes(List<T> v) {
        if (v.size() > 9) {
            throw new ErroAritmetico("um vetor com " + v.size()
                    + " elementos tem permutações demais para listar (o limite é 9 elementos)");
        }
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

    public static long matematica_fibonacci(long n) {
        if (n < 0) {
            throw new ErroAritmetico("fibonacci(" + n + "): a posição não pode ser negativa");
        }
        long a = 0;
        long b = 1;
        for (long i = 0; i < n; i++) {
            long t = Math.addExact(a, b);
            a = b;
            b = t;
        }
        return a;
    }

    public static boolean matematica_ePrimo(long n) {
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

    public static List<Long> matematica_primos(long limite) {
        if (limite > 10_000_000) {
            throw new ErroAritmetico("primos até " + limite + ": o limite é 10.000.000");
        }
        List<Long> r = new ArrayList<>();
        for (long i = 2; i <= limite; i++) {
            if (matematica_ePrimo(i)) {
                r.add(i);
            }
        }
        return r;
    }

    public static List<Double> matematica_bhaskara(double a, double b, double c) {
        if (a == 0.0) {
            throw new ErroAritmetico("bhaskara com a = 0: a equação não é do segundo grau");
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

    public static double matematica_hipotenusa(double a, double b) {
        return Math.hypot(a, b);
    }

    private static double num(Object x) {
        return ((Number) x).doubleValue();
    }

    /** Os números de um ponto, de um vetor ou da linha de uma matriz. */
    private static double[] numeros(Object v, String oQue) {
        if (!(v instanceof List<?> itens)) {
            throw errado(oQue + " precisa ser um vetor de números", v);
        }
        double[] r = new double[itens.size()];
        for (int i = 0; i < r.length; i++) {
            Object x = itens.get(i);
            if (!(x instanceof Long || x instanceof Integer || x instanceof Double)) {
                throw errado(oQue + " precisa ter só números", x);
            }
            r[i] = num(x);
        }
        return r;
    }

    private static double[][] doisVetores(List<?> u, List<?> v, String oQue) {
        double[] a = numeros(u, oQue);
        double[] b = numeros(v, oQue);
        if (a.length != b.length) {
            throw new ErroAritmetico("os vetores têm tamanhos diferentes (" + a.length + " e " + b.length + ")");
        }
        return new double[][] {a, b};
    }

    private static List<Double> reais(double... v) {
        List<Double> r = new ArrayList<>();
        for (double x : v) {
            r.add(x);
        }
        return r;
    }

    private static double somaDosProdutos(double[] a, double[] b) {
        double s = 0;
        for (int i = 0; i < a.length; i++) {
            s += a[i] * b[i];
        }
        return s;
    }

    private static double existe(double x, String oQue) {
        if (Double.isNaN(x)) {
            throw new ErroDeConversao(oQue + ": o resultado não é um número");
        }
        return x;
    }

    public static double matematica_raiz(double x) {
        if (x < 0) {
            throw new ErroDeConversao("raiz de número negativo (" + texto(x) + ")");
        }
        return Math.sqrt(x);
    }

    public static double matematica_potencia(double a, double b) {
        return existe(Math.pow(a, b), "potencia");
    }

    public static double matematica_seno(double x) {
        return Math.sin(x);
    }

    public static double matematica_cosseno(double x) {
        return Math.cos(x);
    }

    public static double matematica_tangente(double x) {
        return Math.tan(x);
    }

    public static double matematica_arcoSeno(double x) {
        return existe(Math.asin(x), "arcoSeno");
    }

    public static double matematica_arcoCosseno(double x) {
        return existe(Math.acos(x), "arcoCosseno");
    }

    public static double matematica_arcoTangente(double x) {
        return Math.atan(x);
    }

    public static double matematica_arcoTangente2(double y, double x) {
        return Math.atan2(y, x);
    }

    public static double matematica_exp(double x) {
        return Math.exp(x);
    }

    public static double matematica_log10(double x) {
        return existe(Math.log10(x), "log10");
    }

    public static double matematica_distancia(List<?> p, List<?> q) {
        double[][] v = doisVetores(p, q, "o ponto");
        double s = 0;
        for (int i = 0; i < v[0].length; i++) {
            double d = v[0][i] - v[1][i];
            s += d * d;
        }
        return Math.sqrt(s);
    }

    public static List<Double> matematica_pontoMedio(List<?> p, List<?> q) {
        double[][] v = doisVetores(p, q, "o ponto");
        for (int i = 0; i < v[0].length; i++) {
            v[0][i] = (v[0][i] + v[1][i]) / 2;
        }
        return reais(v[0]);
    }

    public static double matematica_inclinacao(List<?> p, List<?> q) {
        double[] a = numeros(p, "o ponto");
        double[] b = numeros(q, "o ponto");
        if (a.length != 2 || b.length != 2) {
            throw new ErroAritmetico("a inclinação é calculada entre pontos do plano: [x, y]");
        }
        if (a[0] == b[0]) {
            throw new ErroAritmetico("os dois pontos estão na mesma vertical: a reta não tem inclinação");
        }
        return (b[1] - a[1]) / (b[0] - a[0]);
    }

    public static double matematica_areaPoligono(List<? extends List<?>> v) {
        double[][] p = new double[v.size()][];
        boolean plano = v.size() >= 3;
        for (int i = 0; i < p.length; i++) {
            p[i] = numeros(v.get(i), "cada vértice");
            plano &= p[i].length == 2;
        }
        if (!plano) {
            throw new ErroAritmetico("o polígono precisa de pelo menos 3 vértices [x, y]");
        }
        double s = 0;
        for (int i = 0; i < p.length; i++) {
            double[] a = p[i];
            double[] b = p[(i + 1) % p.length];
            s += a[0] * b[1] - b[0] * a[1];
        }
        return Math.abs(s) / 2;
    }

    public static double matematica_produtoEscalar(List<?> u, List<?> v) {
        double[][] p = doisVetores(u, v, "o vetor");
        return somaDosProdutos(p[0], p[1]);
    }

    public static List<Double> matematica_produtoVetorial(List<?> u, List<?> v) {
        double[] a = numeros(u, "o vetor");
        double[] b = numeros(v, "o vetor");
        if (a.length != 3 || b.length != 3) {
            throw new ErroAritmetico("o produto vetorial é definido para vetores de 3 coordenadas");
        }
        return reais(a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]);
    }

    public static double matematica_norma(List<?> v) {
        double[] a = numeros(v, "o vetor");
        return Math.sqrt(somaDosProdutos(a, a));
    }

    public static List<Double> matematica_normalizar(List<?> v) {
        double n = matematica_norma(v);
        if (n == 0) {
            throw new ErroAritmetico("o vetor nulo não tem direção para normalizar");
        }
        double[] a = numeros(v, "o vetor");
        for (int i = 0; i < a.length; i++) {
            a[i] /= n;
        }
        return reais(a);
    }

    public static List<Double> matematica_somarVetores(List<?> u, List<?> v) {
        double[][] p = doisVetores(u, v, "o vetor");
        for (int i = 0; i < p[0].length; i++) {
            p[0][i] += p[1][i];
        }
        return reais(p[0]);
    }

    public static List<Double> matematica_subtrairVetores(List<?> u, List<?> v) {
        double[][] p = doisVetores(u, v, "o vetor");
        for (int i = 0; i < p[0].length; i++) {
            p[0][i] -= p[1][i];
        }
        return reais(p[0]);
    }

    public static List<Double> matematica_multiplicarVetor(List<?> v, double k) {
        double[] a = numeros(v, "o vetor");
        for (int i = 0; i < a.length; i++) {
            a[i] *= k;
        }
        return reais(a);
    }

    public static double matematica_anguloEntre(List<?> u, List<?> v) {
        double[][] p = doisVetores(u, v, "o vetor");
        double a = Math.sqrt(somaDosProdutos(p[0], p[0]));
        double b = Math.sqrt(somaDosProdutos(p[1], p[1]));
        if (a == 0 || b == 0) {
            throw new ErroAritmetico("o vetor nulo não forma ângulo com outro vetor");
        }
        return Math.acos(Math.max(-1, Math.min(1, somaDosProdutos(p[0], p[1]) / (a * b))));
    }

    private static double[][] matriz(List<? extends List<?>> m) {
        double[][] r = new double[m.size()][];
        for (int i = 0; i < r.length; i++) {
            r[i] = numeros(m.get(i), "cada linha da matriz");
        }
        for (double[] l : r) {
            if (l.length != r[0].length) {
                throw new ErroAritmetico("as linhas da matriz têm tamanhos diferentes");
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

    public static List<List<Double>> matematica_identidade(long n) {
        if (n < 0 || n > 1000) {
            throw new ErroAritmetico("identidade(" + n + "): o tamanho vai de 0 a 1000");
        }
        double[][] m = new double[(int) n][(int) n];
        for (int i = 0; i < n; i++) {
            m[i][i] = 1;
        }
        return lista(m);
    }

    public static List<List<Double>> matematica_transposta(List<? extends List<?>> a) {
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

    public static List<List<Double>> matematica_somarMatrizes(List<? extends List<?>> a, List<? extends List<?>> b) {
        double[][] x = matriz(a);
        double[][] y = matriz(b);
        if (x.length != y.length || (x.length > 0 && x[0].length != y[0].length)) {
            throw new ErroAritmetico("só dá para somar matrizes do mesmo tamanho");
        }
        for (int i = 0; i < x.length; i++) {
            for (int j = 0; j < x[i].length; j++) {
                x[i][j] += y[i][j];
            }
        }
        return lista(x);
    }

    public static List<List<Double>> matematica_multiplicarMatrizes(List<? extends List<?>> a, List<? extends List<?>> b) {
        double[][] x = matriz(a);
        double[][] y = matriz(b);
        int colunas = x.length == 0 ? 0 : x[0].length;
        if (colunas != y.length) {
            throw new ErroAritmetico("a primeira matriz tem " + colunas + " colunas e a segunda tem " + y.length
                    + " linhas; precisam ser iguais");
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
                throw new ErroAritmetico(oQue + " só existe para matrizes quadradas (mesmo número de linhas e colunas)");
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

    public static double matematica_determinante(List<? extends List<?>> a) {
        double[][] m = matriz(a);
        quadrada(m, "o determinante");
        return (Double) gauss(m, false)[0];
    }

    public static List<List<Double>> matematica_inversa(List<? extends List<?>> a) {
        double[][] m = matriz(a);
        quadrada(m, "a inversa");
        Object inv = gauss(m, true)[1];
        if (inv == null) {
            throw new ErroAritmetico("a matriz não tem inversa (o determinante é zero)");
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

    /** A data de hoje como dd/mm/aaaa (horário UTC), como no Gandr. */
    // ----- dados: tabela, série e agrupamento -----

    /** Uma tabela de colunas com nome, todas do mesmo tamanho. */
    static final class Tabela implements Nativo {
        List<String> nomes = new ArrayList<>();
        List<List<Object>> cols = new ArrayList<>();
        int n;

        public String tipoGandr() {
            return "tabela";
        }

        @Override
        public String toString() {
            return renderizarTab(this, false);
        }

        static Tabela comNomes(List<String> nomes) {
            Tabela t = new Tabela();
            t.nomes = new ArrayList<>(nomes);
            for (int i = 0; i < nomes.size(); i++) {
                t.cols.add(new ArrayList<>());
            }
            return t;
        }

        Tabela copia() {
            Tabela t = new Tabela();
            t.nomes = new ArrayList<>(nomes);
            for (List<Object> c : cols) {
                t.cols.add(new ArrayList<>(c));
            }
            t.n = n;
            return t;
        }

        int posicao(String nome) {
            return nomes.indexOf(nome);
        }

        int pos(String nome) {
            int p = nomes.indexOf(nome);
            if (p < 0) {
                throw new ErroDeChave("a tabela não tem a coluna \"" + nome + "\"");
            }
            return p;
        }

        Map<String, Object> linha(int i) {
            Map<String, Object> d = new LinkedHashMap<>();
            for (int c = 0; c < nomes.size(); c++) {
                d.put(nomes.get(c), cols.get(c).get(i));
            }
            return d;
        }

        int posicaoLinha(long i) {
            long j = i < 0 ? i + n : i;
            if (j < 0 || j >= n) {
                throw foraDados(i, n, "a tabela", "linha");
            }
            return (int) j;
        }

        Tabela tomar(List<Integer> idx) {
            Tabela t = new Tabela();
            t.nomes = new ArrayList<>(nomes);
            for (List<Object> c : cols) {
                List<Object> nova = new ArrayList<>(idx.size());
                for (int i : idx) {
                    nova.add(c.get(i));
                }
                t.cols.add(nova);
            }
            t.n = idx.size();
            return t;
        }

        void porColuna(String nome, List<Object> vals) {
            vals = normalizarDados(vals);
            if (nomes.isEmpty()) {
                n = vals.size();
            }
            int p = posicao(nome);
            if (p >= 0) {
                cols.set(p, vals);
            } else {
                nomes.add(nome);
                cols.add(vals);
            }
        }

        Tabela selecionar(List<String> quais) {
            Tabela t = new Tabela();
            t.n = n;
            for (String q : quais) {
                int p = pos(q);
                t.nomes.add(q);
                t.cols.add(new ArrayList<>(cols.get(p)));
            }
            return t;
        }

        void acrescentarLinha(List<Object> vals) {
            for (int c = 0; c < cols.size() && c < vals.size(); c++) {
                cols.get(c).add(vals.get(c));
            }
            n++;
        }

        Tabela normalizarTodas() {
            cols.replaceAll(Gandr::normalizarDados);
            return this;
        }

        Object indice(Object i) {
            i = numDados(i);
            if (i instanceof String nome) {
                return new Serie(nome, cols.get(pos(nome)));
            }
            if (i instanceof Long k) {
                return linha(posicaoLinha(k));
            }
            List<Object> vals = valoresDe(i);
            if (vals != null && vals.stream().allMatch(x -> x instanceof Boolean)) {
                if (vals.size() != n) {
                    throw new Erro("o filtro tem " + vals.size() + " lógicos, mas a tabela tem " + n + " linhas");
                }
                List<Integer> idx = new ArrayList<>();
                for (int k = 0; k < n; k++) {
                    if ((Boolean) vals.get(k)) {
                        idx.add(k);
                    }
                }
                return tomar(idx);
            }
            List<String> q = nomesDe(i);
            return selecionar(q == null ? List.of() : q);
        }

        void guardar(Object i, Object v) {
            if (!(i instanceof String nome)) {
                throw new ErroDeTipo("para pôr uma coluna use tabela[\"nome\"] = valores (recebeu " + tipoDe(i)
                        + " entre os colchetes)");
            }
            porColuna(nome, valoresColuna(this, v));
        }
    }

    /** Uma coluna solta: valores com um nome. */
    static final class Serie implements Nativo {
        final String nome;
        final List<Object> vals;

        Serie(String nome, List<Object> vals) {
            this.nome = nome;
            this.vals = normalizarDados(vals);
        }

        public String tipoGandr() {
            return "série";
        }

        @Override
        public String toString() {
            return renderizarSerie(this, false);
        }

        int posicao(long i) {
            int k = vals.size();
            long j = i < 0 ? i + k : i;
            if (j < 0 || j >= k) {
                throw foraDados(i, k, "a série", "valor");
            }
            return (int) j;
        }

        Object indice(Object i) {
            i = numDados(i);
            if (i instanceof Long k) {
                return vals.get(posicao(k));
            }
            throw new ErroDeTipo("a posição numa série é um inteiro, mas recebeu " + tipoDe(i));
        }
    }

    /** As linhas de uma tabela separadas pelos valores de algumas colunas. */
    static final class Agrupamento implements Nativo {
        final Tabela tab;
        final List<String> chaves;
        final List<List<Object>> chavesGrupo = new ArrayList<>();
        final List<List<Integer>> linhasGrupo = new ArrayList<>();

        Agrupamento(Tabela t, List<String> chaves) {
            this.tab = t.copia();
            this.chaves = chaves;
            List<Integer> pos = new ArrayList<>();
            for (String c : chaves) {
                pos.add(t.pos(c));
            }
            Map<String, Integer> indice = new HashMap<>();
            for (int i = 0; i < t.n; i++) {
                List<Object> k = new ArrayList<>();
                for (int p : pos) {
                    k.add(t.cols.get(p).get(i));
                }
                String ck = chaveComposta(k);
                Integer g = indice.get(ck);
                if (g != null) {
                    linhasGrupo.get(g).add(i);
                } else {
                    indice.put(ck, chavesGrupo.size());
                    chavesGrupo.add(k);
                    linhasGrupo.add(new ArrayList<>(List.of(i)));
                }
            }
        }

        public String tipoGandr() {
            return "agrupamento";
        }

        @Override
        public String toString() {
            int g = chavesGrupo.size();
            return "<agrupamento por " + String.join(", ", chaves) + ": " + g + " grupo" + (g == 1 ? "" : "s") + ">";
        }

        Tabela base() {
            Tabela t = Tabela.comNomes(chaves);
            for (List<Object> k : chavesGrupo) {
                t.acrescentarLinha(k);
            }
            return t;
        }

        Tabela aplicar(List<Object[]> regras) {
            Tabela r = base();
            for (Object[] regra : regras) {
                int c = (Integer) regra[0];
                List<Object> vals = new ArrayList<>();
                for (List<Integer> linhas : linhasGrupo) {
                    List<Object> grupo = new ArrayList<>();
                    for (int i : linhas) {
                        grupo.add(tab.cols.get(c).get(i));
                    }
                    vals.add(agregarDados(regra[1], grupo));
                }
                r.porColuna((String) regra[2], vals);
            }
            return r.normalizarTodas();
        }

        Tabela emTodas(String nome, boolean soNumericas) {
            List<Object[]> regras = new ArrayList<>();
            for (int i = 0; i < tab.nomes.size(); i++) {
                String n = tab.nomes.get(i);
                if (chaves.contains(n)) {
                    continue;
                }
                List<Object> c = tab.cols.get(i);
                boolean entra = soNumericas ? numericaDados(c)
                        : !tipoColuna(c).equals("qualquer") && c.stream().anyMatch(v -> v != null);
                if (entra) {
                    regras.add(new Object[] { i, nome, n });
                }
            }
            return aplicar(regras);
        }
    }

    record ColunaTexto(String cab, List<String> cels, boolean direita) {
    }

    /** Inteiros e reais pequenos do Java viram os do Gandr (long e double). */
    static Object numDados(Object v) {
        if (v instanceof Integer || v instanceof Short || v instanceof Byte) {
            return ((Number) v).longValue();
        }
        if (v instanceof Float f) {
            return (double) f;
        }
        return v;
    }

    /** Uma coluna que mistura inteiros e reais vira toda real. */
    static List<Object> normalizarDados(List<Object> vals) {
        List<Object> r = new ArrayList<>(vals.size());
        boolean temReal = false;
        boolean soNumeros = true;
        for (Object v : vals) {
            Object x = numDados(v);
            r.add(x);
            if (x instanceof Double) {
                temReal = true;
            } else if (x != null && !(x instanceof Long)) {
                soNumeros = false;
            }
        }
        if (temReal && soNumeros) {
            r.replaceAll(x -> x instanceof Long l ? (Object) (double) l : x);
        }
        return r;
    }

    static String tipoColuna(List<Object> vals) {
        String tipo = null;
        for (Object v : vals) {
            if (v == null) {
                continue;
            }
            String t;
            if (v instanceof Long || v instanceof Integer) {
                t = "inteiro";
            } else if (v instanceof Double) {
                t = "real";
            } else if (v instanceof String || v instanceof Character) {
                t = "texto";
            } else if (v instanceof Boolean) {
                t = "lógico";
            } else {
                return "qualquer";
            }
            if (tipo == null || tipo.equals(t)) {
                tipo = t;
            } else if ((tipo.equals("inteiro") && t.equals("real")) || (tipo.equals("real") && t.equals("inteiro"))) {
                tipo = "real";
            } else {
                return "qualquer";
            }
        }
        return tipo == null ? "qualquer" : tipo;
    }

    static boolean numericaDados(List<Object> vals) {
        String t = tipoColuna(vals);
        return (t.equals("inteiro") || t.equals("real")) && vals.stream().anyMatch(v -> v != null);
    }

    /** Uma chave para comparar valores de grupos e junções (1 e 1.0 casam). */
    static String chaveDados(Object v) {
        v = numDados(v);
        if (v == null) {
            return "0";
        }
        if (v instanceof Long n) {
            return "n" + n;
        }
        if (v instanceof Double r) {
            if (r == Math.rint(r) && Math.abs(r) < 9e15) {
                return "n" + (long) (double) r;
            }
            return "r" + Double.doubleToRawLongBits(r);
        }
        if (v instanceof String t) {
            return "t" + t;
        }
        if (v instanceof Character c) {
            return "t" + c;
        }
        if (v instanceof Boolean b) {
            return "l" + b;
        }
        return "o" + exibir(v, true, new IdentityHashMap<>());
    }

    static String chaveComposta(List<Object> vs) {
        StringBuilder s = new StringBuilder();
        for (int i = 0; i < vs.size(); i++) {
            if (i > 0) {
                s.append('\u0001');
            }
            s.append(chaveDados(vs.get(i)));
        }
        return s.toString();
    }

    static ErroDeIndice foraDados(long i, int n, String quem, String item) {
        String faixa;
        if (n == 0) {
            faixa = quem + " está vazia";
        } else if (n == 1) {
            faixa = quem + " tem 1 " + item + " (posição 0)";
        } else {
            faixa = quem + " tem " + n + " " + item + (item.equals("valor") ? "es" : "s") + " (posições 0 a " + (n - 1)
                    + ")";
        }
        return new ErroDeIndice("posição " + i + " fora dos limites: " + faixa);
    }

    /** Os valores de um vetor, tupla, intervalo ou série (`null` se não for nenhum). */
    static List<Object> valoresDe(Object v) {
        if (v instanceof List<?> l) {
            List<Object> r = new ArrayList<>(l.size());
            for (Object x : l) {
                r.add(numDados(x));
            }
            return r;
        }
        if (v instanceof Tupla t) {
            List<Object> r = new ArrayList<>();
            for (Object x : t.itens()) {
                r.add(numDados(x));
            }
            return r;
        }
        if (v instanceof Intervalo f) {
            List<Object> r = new ArrayList<>();
            for (long x : f) {
                r.add(x);
            }
            return r;
        }
        if (v instanceof Serie s) {
            return new ArrayList<>(s.vals);
        }
        return null;
    }

    static String nomeChave(Object k) {
        return k instanceof String t ? t : texto(k);
    }

    /** Os campos de um registro: dicionário ou objeto (`null` se não for registro). */
    static List<Map.Entry<String, Object>> camposDados(Object v) {
        List<Map.Entry<String, Object>> r = new ArrayList<>();
        if (v instanceof Map<?, ?> m) {
            for (Map.Entry<?, ?> e : m.entrySet()) {
                r.add(new AbstractMap.SimpleEntry<>(nomeChave(e.getKey()), numDados(e.getValue())));
            }
            return r;
        }
        if (v == null || v instanceof Nativo || v instanceof Tupla || v instanceof Collection<?>) {
            return null;
        }
        Map<String, Object> c = camposDoObjeto(v);
        if (c == null) {
            return null;
        }
        for (Map.Entry<String, Object> e : c.entrySet()) {
            r.add(new AbstractMap.SimpleEntry<>(e.getKey(), numDados(e.getValue())));
        }
        return r;
    }

    static Tabela deRegistros(List<Object> regs) {
        Tabela t = new Tabela();
        List<List<Map.Entry<String, Object>>> lidos = new ArrayList<>();
        for (int i = 0; i < regs.size(); i++) {
            Object r = regs.get(i);
            List<Map.Entry<String, Object>> c = camposDados(r);
            if (c == null) {
                throw new Erro("o elemento " + i + " é " + tipoDe(r)
                        + ", mas os outros são registros (dicionários ou objetos)");
            }
            for (Map.Entry<String, Object> e : c) {
                if (t.posicao(e.getKey()) < 0) {
                    t.nomes.add(e.getKey());
                    t.cols.add(new ArrayList<>());
                }
            }
            lidos.add(c);
        }
        for (List<Map.Entry<String, Object>> c : lidos) {
            List<Object> linha = new ArrayList<>(Collections.nCopies(t.nomes.size(), null));
            for (Map.Entry<String, Object> e : c) {
                linha.set(t.posicao(e.getKey()), e.getValue());
            }
            t.acrescentarLinha(linha);
        }
        return t.normalizarTodas();
    }

    static Tabela deLinhas(List<Object> linhas, List<String> nomes) {
        List<Object> primeira = valoresDe(linhas.get(0));
        int largura = primeira == null ? 0 : primeira.size();
        if (nomes == null) {
            nomes = new ArrayList<>();
            for (int i = 0; i < largura; i++) {
                nomes.add(String.valueOf(i));
            }
        }
        Tabela t = Tabela.comNomes(nomes);
        for (int i = 0; i < linhas.size(); i++) {
            Object l = linhas.get(i);
            if (!(l instanceof List<?> || l instanceof Tupla)) {
                throw new Erro("a linha " + i + " é " + tipoDe(l) + ", mas a primeira é um vetor");
            }
            List<Object> vals = valoresDe(l);
            if (vals.size() != t.nomes.size()) {
                throw new Erro("a linha " + i + " tem " + vals.size() + " valores, mas a tabela tem " + t.nomes.size()
                        + " colunas");
            }
            t.acrescentarLinha(vals);
        }
        return t.normalizarTodas();
    }

    static Tabela deColunas(Map<?, ?> d) {
        Integer n = null;
        for (Object v : d.values()) {
            List<Object> vals = valoresDe(v);
            if (vals != null) {
                if (n == null) {
                    n = vals.size();
                } else if (n != vals.size()) {
                    throw new Erro("as colunas têm tamanhos diferentes: " + n + " e " + vals.size());
                }
            }
        }
        int k = n == null ? 1 : n;
        Tabela t = new Tabela();
        t.n = k;
        for (Map.Entry<?, ?> e : d.entrySet()) {
            List<Object> vals = valoresDe(e.getValue());
            if (vals == null) {
                vals = new ArrayList<>(Collections.nCopies(k, numDados(e.getValue())));
            }
            t.nomes.add(nomeChave(e.getKey()));
            t.cols.add(normalizarDados(vals));
        }
        return t;
    }

    static List<String> nomesDe(Object v) {
        if (v == null) {
            return null;
        }
        if (v instanceof String t) {
            return new ArrayList<>(List.of(t));
        }
        List<Object> vals = valoresDe(v);
        if (vals == null) {
            throw new ErroDeTipo("esperava o nome de uma coluna ou um vetor de nomes, mas recebeu " + tipoDe(v));
        }
        List<String> r = new ArrayList<>();
        for (Object x : vals) {
            if (!(x instanceof String t)) {
                throw new ErroDeTipo("os nomes de colunas precisam ser textos, mas recebeu " + tipoDe(x));
            }
            r.add(t);
        }
        return r;
    }

    static Tabela tabDe(Object origem, List<String> nomes) {
        Tabela t;
        if (origem == null) {
            return Tabela.comNomes(nomes == null ? List.of() : nomes);
        } else if (origem instanceof Map<?, ?> d) {
            t = deColunas(d);
        } else if (origem instanceof List<?> l) {
            List<Object> itens = new ArrayList<>(l);
            if (itens.isEmpty()) {
                return Tabela.comNomes(nomes == null ? List.of() : nomes);
            }
            if (itens.get(0) instanceof List<?> || itens.get(0) instanceof Tupla) {
                return deLinhas(itens, nomes);
            }
            t = deRegistros(itens);
        } else if (origem instanceof Tabela o) {
            t = o.copia();
        } else if (origem instanceof Serie s) {
            t = new Tabela();
            t.porColuna(s.nome.isEmpty() ? "valores" : s.nome, new ArrayList<>(s.vals));
        } else {
            throw new Erro("não sei fazer uma tabela de " + tipoDe(origem));
        }
        return nomes == null ? t : t.selecionar(nomes);
    }

    /** Uma célula de CSV: vazia vira nulo, números viram números, verdadeiro e falso viram lógicos. */
    static Object celulaDados(String s) {
        String t = apara(s);
        if (t.isEmpty()) {
            return null;
        }
        Object n = numeroFmt(t);
        if (n != null) {
            return n;
        }
        if (t.equals("verdadeiro")) {
            return true;
        }
        if (t.equals("falso")) {
            return false;
        }
        return s;
    }

    static Tabela deCsvDados(String texto, String sep) {
        List<List<String>> linhas = new ArrayList<>(lerCsvFmt(texto, sep));
        while (!linhas.isEmpty() && linhas.get(linhas.size() - 1).size() == 1
                && linhas.get(linhas.size() - 1).get(0).isEmpty()) {
            linhas.remove(linhas.size() - 1);
        }
        if (linhas.isEmpty()) {
            return new Tabela();
        }
        Tabela tab = Tabela.comNomes(linhas.remove(0));
        for (int i = 0; i < linhas.size(); i++) {
            List<String> l = linhas.get(i);
            if (l.size() == 1 && l.get(0).isEmpty()) {
                continue;
            }
            if (l.size() > tab.nomes.size()) {
                throw new Erro("a linha " + (i + 2) + " do CSV tem " + l.size() + " células, mas o cabeçalho tem "
                        + tab.nomes.size());
            }
            List<Object> vals = new ArrayList<>();
            for (String c : l) {
                vals.add(celulaDados(c));
            }
            while (vals.size() < tab.nomes.size()) {
                vals.add(null);
            }
            tab.acrescentarLinha(vals);
        }
        return tab.normalizarTodas();
    }

    static String paraCsvDados(Tabela t, String sep) {
        StringBuilder s = new StringBuilder();
        List<String> cab = new ArrayList<>();
        for (String n : t.nomes) {
            cab.add(celulaCsv(n, sep));
        }
        s.append(String.join(sep, cab)).append('\n');
        for (int i = 0; i < t.n; i++) {
            List<String> cel = new ArrayList<>();
            for (List<Object> c : t.cols) {
                cel.add(celulaCsv(c.get(i), sep));
            }
            s.append(String.join(sep, cel)).append('\n');
        }
        return s.toString();
    }

    static String paraJsonDados(Tabela t) {
        List<Object> linhas = new ArrayList<>();
        for (int i = 0; i < t.n; i++) {
            linhas.add(t.linha(i));
        }
        return formatos_json(linhas, 2L);
    }

    static Tabela deJsonDados(String texto) {
        Object v = formatos_lerJson(texto);
        if (v instanceof List<?> || v instanceof Map<?, ?>) {
            return tabDe(v, null);
        }
        throw new Erro("o JSON tem " + tipoDe(v)
                + ", mas a tabela precisa de uma lista de objetos ou de um objeto de colunas");
    }

    // exibição

    static boolean faixaNormal(double r) {
        return Double.isFinite(r) && Math.abs(r) < 1e15 && (r == 0.0 || Math.abs(r) >= 1e-6);
    }

    static int casasColuna(List<Object> vals) {
        int casas = 1;
        for (Object v : vals) {
            if (v instanceof Double r && faixaNormal(r)) {
                String s = casasFixas(r, 6);
                int fim = s.length();
                while (fim > 0 && s.charAt(fim - 1) == '0') {
                    fim--;
                }
                s = s.substring(0, fim);
                int p = s.indexOf('.');
                casas = Math.max(casas, p < 0 ? 0 : s.length() - p - 1);
            }
        }
        return casas;
    }

    static String textoCelula(Object v, int casas) {
        if (v == null) {
            return "nulo";
        }
        if (v instanceof Double r) {
            if (!faixaNormal(r)) {
                return texto((double) r);
            }
            String s = casasFixas(r, casas);
            if (s.startsWith("-") && s.substring(1).chars().allMatch(c -> c == '0' || c == '.')) {
                return s.substring(1);
            }
            return s;
        }
        return texto(v);
    }

    static int larguraDados(String s) {
        return s.codePointCount(0, s.length());
    }

    static String alinhar(List<ColunaTexto> colunas) {
        List<Integer> larguras = new ArrayList<>();
        for (ColunaTexto c : colunas) {
            int l = larguraDados(c.cab());
            for (String s : c.cels()) {
                l = Math.max(l, larguraDados(s));
            }
            larguras.add(l);
        }
        int n = colunas.isEmpty() ? 0 : colunas.get(0).cels().size();
        List<String> linhas = new ArrayList<>();
        for (int i = -1; i < n; i++) {
            List<String> cels = new ArrayList<>();
            for (int c = 0; c < colunas.size(); c++) {
                ColunaTexto col = colunas.get(c);
                String s = i < 0 ? col.cab() : col.cels().get(i);
                String pad = " ".repeat(Math.max(0, larguras.get(c) - larguraDados(s)));
                cels.add(col.direita() ? pad + s : s + pad);
            }
            linhas.add(aparaFim(String.join("  ", cels)));
        }
        return String.join("\n", linhas);
    }

    /** As posições a mostrar: todas, ou o começo e o fim (-1 é a linha "..."). */
    static List<Integer> posicoesDados(int n, boolean inteira) {
        List<Integer> r = new ArrayList<>();
        if (inteira || n <= 20) {
            for (int i = 0; i < n; i++) {
                r.add(i);
            }
        } else {
            for (int i = 0; i < 5; i++) {
                r.add(i);
            }
            r.add(-1);
            for (int i = n - 5; i < n; i++) {
                r.add(i);
            }
        }
        return r;
    }

    static String renderizarTab(Tabela t, boolean inteira) {
        if (t.nomes.isEmpty()) {
            return "tabela vazia (" + t.n + " linhas, nenhuma coluna)";
        }
        List<Integer> pos = posicoesDados(t.n, inteira);
        List<ColunaTexto> colunas = new ArrayList<>();
        List<String> idx = new ArrayList<>();
        for (int p : pos) {
            idx.add(p < 0 ? "..." : String.valueOf(p));
        }
        colunas.add(new ColunaTexto("", idx, true));
        for (int c = 0; c < t.nomes.size(); c++) {
            List<Object> col = t.cols.get(c);
            int casas = casasColuna(col);
            List<String> cels = new ArrayList<>();
            for (int p : pos) {
                cels.add(p < 0 ? "..." : textoCelula(col.get(p), casas));
            }
            String tipo = tipoColuna(col);
            colunas.add(new ColunaTexto(t.nomes.get(c), cels, tipo.equals("inteiro") || tipo.equals("real")));
        }
        String s = alinhar(colunas);
        if (t.n == 0) {
            s += "\n(nenhuma linha)";
        } else if (pos.size() < t.n) {
            s += "\n[" + t.n + " linhas x " + t.nomes.size() + " colunas]";
        }
        return s;
    }

    static String renderizarSerie(Serie s, boolean inteira) {
        List<Integer> pos = posicoesDados(s.vals.size(), inteira);
        int casas = casasColuna(s.vals);
        String tipo = tipoColuna(s.vals);
        List<String> idx = new ArrayList<>();
        List<String> cels = new ArrayList<>();
        for (int p : pos) {
            idx.add(p < 0 ? "..." : String.valueOf(p));
            cels.add(p < 0 ? "..." : textoCelula(s.vals.get(p), casas));
        }
        String corpo = alinhar(List.of(new ColunaTexto("", idx, true),
                new ColunaTexto("", cels, tipo.equals("inteiro") || tipo.equals("real"))));
        int q = corpo.indexOf('\n');
        corpo = q < 0 ? "" : corpo.substring(q + 1);
        List<String> rodape = new ArrayList<>();
        if (!s.nome.isEmpty()) {
            rodape.add("nome: " + s.nome);
        }
        if (pos.size() < s.vals.size() || s.vals.isEmpty()) {
            rodape.add("tamanho: " + s.vals.size());
        }
        rodape.add("tipo: " + tipo);
        return corpo.isEmpty() ? String.join(", ", rodape) : corpo + "\n" + String.join(", ", rodape);
    }

    // estatística

    static List<Double> numerosDados(List<Object> vals, String oQue) {
        List<Double> r = new ArrayList<>();
        for (Object v : vals) {
            if (v == null) {
                continue;
            }
            if (v instanceof Long l) {
                r.add((double) l);
            } else if (v instanceof Double d) {
                r.add(d);
            } else {
                throw new ErroDeTipo(oQue + " precisa de números, mas achou " + tipoDe(v));
            }
        }
        return r;
    }

    static Double mediaDados(List<Double> x) {
        if (x.isEmpty()) {
            return null;
        }
        double s = 0;
        for (double v : x) {
            s += v;
        }
        return s / x.size();
    }

    static Double varianciaDados(List<Double> x) {
        if (x.size() < 2) {
            return null;
        }
        double m = mediaDados(x);
        double s = 0;
        for (double v : x) {
            s += (v - m) * (v - m);
        }
        return s / (x.size() - 1);
    }

    static Double desvioDados(List<Double> x) {
        Double v = varianciaDados(x);
        return v == null ? null : Math.sqrt(v);
    }

    /** Quantil com interpolação linear (o mesmo do pandas e do numpy). */
    static Double quantilDados(List<Double> x, double q) {
        if (x.isEmpty()) {
            return null;
        }
        List<Double> v = new ArrayList<>(x);
        v.sort(Double::compare);
        double p = q * (v.size() - 1);
        int i = (int) Math.floor(p);
        double f = p - Math.floor(p);
        return i + 1 < v.size() ? v.get(i) + (v.get(i + 1) - v.get(i)) * f : v.get(i);
    }

    static Object extremoDados(List<Object> vals, boolean maior) {
        Object melhor = null;
        for (Object v : vals) {
            if (v == null) {
                continue;
            }
            if (melhor == null) {
                melhor = v;
            } else {
                int o = comparar(v, melhor);
                if ((maior && o > 0) || (!maior && o < 0)) {
                    melhor = v;
                }
            }
        }
        return melhor;
    }

    static Object somarDados(List<Object> itens) {
        long n = 0;
        double r = 0;
        boolean real = false;
        for (Object x : itens) {
            if (x instanceof Long l) {
                if (real) {
                    r += l;
                } else {
                    n = Math.addExact(n, l);
                }
            } else if (x instanceof Double d) {
                if (!real) {
                    real = true;
                    r = n;
                }
                r += d;
            } else {
                throw new ErroDeTipo("somar precisa de números, mas recebeu " + tipoDe(x));
            }
        }
        return real ? (Object) r : (Object) n;
    }

    static List<Object> presentes(List<Object> vals) {
        List<Object> r = new ArrayList<>();
        for (Object v : vals) {
            if (v != null) {
                r.add(v);
            }
        }
        return r;
    }

    /** Aplica uma agregação (pelo nome, ou uma função que recebe o vetor). */
    static Object agregarDados(Object regra, List<Object> vals) {
        if (!(regra instanceof String nome)) {
            return numDados(chamarValor(regra, new ArrayList<>(vals)));
        }
        List<Object> pres = presentes(vals);
        switch (texto_semAcentos(nome).toLowerCase(Locale.ROOT)) {
            case "soma":
                return somarDados(pres);
            case "media":
                return mediaDados(numerosDados(vals, "a média"));
            case "mediana":
                return quantilDados(numerosDados(vals, "a mediana"), 0.5);
            case "minimo":
                return extremoDados(vals, false);
            case "maximo":
                return extremoDados(vals, true);
            case "contagem":
                return (long) pres.size();
            case "desviopadrao":
                return desvioDados(numerosDados(vals, "o desvio padrão"));
            case "variancia":
                return varianciaDados(numerosDados(vals, "a variância"));
            case "primeiro":
                return pres.isEmpty() ? null : pres.get(0);
            case "ultimo":
                return pres.isEmpty() ? null : pres.get(pres.size() - 1);
            default:
                throw new Erro("não conheço a agregação \"" + nome + "\"");
        }
    }

    static String nomeRegra(Object regra) {
        return regra instanceof String t ? t : "função";
    }

    static boolean ehFuncaoDados(Object v) {
        if (v == null) {
            return false;
        }
        if (v instanceof Function<?, ?> || v instanceof Supplier<?> || v instanceof BiFunction<?, ?, ?>
                || v instanceof Consumer<?> || v instanceof Runnable) {
            return true;
        }
        Class<?> c = v.getClass();
        return c.isSynthetic() || c.getName().contains("$$Lambda");
    }

    static boolean chamarLogico(Object f, Object x) {
        Object r = chamarValor(f, x);
        if (r instanceof Boolean b) {
            return b;
        }
        throw new ErroDeTipo("a função precisa devolver um lógico, mas devolveu " + tipoDe(r));
    }

    static List<Object> valoresColuna(Tabela t, Object v) {
        List<Object> vals = valoresDe(v);
        if (vals != null) {
            if (!t.nomes.isEmpty() && vals.size() != t.n) {
                throw new Erro("a coluna nova tem " + vals.size() + " valores, mas a tabela tem " + t.n + " linhas");
            }
            return vals;
        }
        return new ArrayList<>(Collections.nCopies(Math.max(t.n, t.nomes.isEmpty() ? 1 : 0), numDados(v)));
    }

    static int nOpcional(Object[] a, int i, long padrao) {
        Object x = argumento(a, i);
        long n = x == null ? padrao : inteiroArg(x);
        return (int) Math.max(0, n);
    }

    static Tabela tabArg(Object v) {
        if (v instanceof Tabela t) {
            return t;
        }
        throw new ErroDeTipo("esperava tabela, mas recebeu " + tipoDe(v));
    }

    static List<Integer> faixaIdx(int a, int b) {
        List<Integer> r = new ArrayList<>();
        for (int i = a; i < b; i++) {
            r.add(i);
        }
        return r;
    }

    static List<Object> ordenarDados(List<Object> vals, Comparator<Object> cmp) {
        List<Object> r = new ArrayList<>(vals);
        r.sort(cmp);
        return r;
    }

    /** Compara pondo os ausentes sempre no fim. */
    static int compararAusentes(Object a, Object b, boolean dec) {
        if (a == null && b == null) {
            return 0;
        }
        if (a == null) {
            return 1;
        }
        if (b == null) {
            return -1;
        }
        int o = comparar(a, b);
        return dec ? -o : o;
    }

    // funções do módulo

    public static Tabela dados_tabela(Object... a) {
        return tabDe(argumento(a, 0), nomesDe(argumento(a, 1)));
    }

    public static Serie dados_serie(Object... a) {
        Object v = argumento(a, 0);
        List<Object> vals = valoresDe(v);
        if (vals == null) {
            throw new ErroDeTipo("a série precisa de um vetor de valores, mas recebeu " + tipoDe(v));
        }
        String nome;
        if (argumento(a, 1) != null) {
            nome = textoArg(a[1]);
        } else {
            nome = v instanceof Serie s ? s.nome : "";
        }
        return new Serie(nome, vals);
    }

    public static Tabela dados_lerCsv(Object... a) {
        return deCsvDados(lerArquivo(textoArg(argumento(a, 0))), separadorFmt(a, 1));
    }

    public static Tabela dados_deCsv(Object... a) {
        return deCsvDados(textoArg(argumento(a, 0)), separadorFmt(a, 1));
    }

    public static Tabela dados_lerJson(Object... a) {
        return deJsonDados(lerArquivo(textoArg(argumento(a, 0))));
    }

    public static Tabela dados_deJson(Object... a) {
        return deJsonDados(textoArg(argumento(a, 0)));
    }

    public static Tabela dados_concatenar(Object... a) {
        Object x = argumento(a, 0);
        if (!(x instanceof List<?> lista)) {
            throw new ErroDeTipo("esperava vetor, mas recebeu " + tipoDe(x));
        }
        Tabela r = new Tabela();
        for (int i = 0; i < lista.size(); i++) {
            if (!(lista.get(i) instanceof Tabela t)) {
                throw new ErroDeTipo("o elemento " + i + " é " + tipoDe(lista.get(i)) + ", mas concatenar junta tabelas");
            }
            for (String n : t.nomes) {
                if (r.posicao(n) < 0) {
                    r.nomes.add(n);
                    r.cols.add(new ArrayList<>(Collections.nCopies(r.n, null)));
                }
            }
            for (int k = 0; k < t.n; k++) {
                List<Object> linha = new ArrayList<>();
                for (String n : r.nomes) {
                    int p = t.posicao(n);
                    linha.add(p < 0 ? null : t.cols.get(p).get(k));
                }
                r.acrescentarLinha(linha);
            }
        }
        return r.normalizarTodas();
    }

    // métodos da tabela

    public static Tupla tabela_formato(Object t, Object... a) {
        Tabela x = tabArg(t);
        return tupla((long) x.n, (long) x.nomes.size());
    }

    public static Tupla tabela_forma(Object t, Object... a) {
        return tabela_formato(t, a);
    }

    public static long tabela_tamanho(Object t, Object... a) {
        return tabArg(t).n;
    }

    public static List<String> tabela_colunas(Object t, Object... a) {
        return new ArrayList<>(tabArg(t).nomes);
    }

    public static Map<String, Object> tabela_tipos(Object t, Object... a) {
        Tabela x = tabArg(t);
        Map<String, Object> d = new LinkedHashMap<>();
        for (int c = 0; c < x.nomes.size(); c++) {
            d.put(x.nomes.get(c), tipoColuna(x.cols.get(c)));
        }
        return d;
    }

    public static String tabela_info(Object t, Object... a) {
        Tabela x = tabArg(t);
        List<String> tipos = new ArrayList<>();
        List<String> cheios = new ArrayList<>();
        for (List<Object> c : x.cols) {
            tipos.add(tipoColuna(c));
            cheios.add(String.valueOf(presentes(c).size()));
        }
        int k = x.nomes.size();
        return "tabela com " + x.n + " linha" + (x.n == 1 ? "" : "s") + " e " + k + " coluna" + (k == 1 ? "" : "s")
                + "\n" + alinhar(List.of(new ColunaTexto("coluna", x.nomes, false), new ColunaTexto("tipo", tipos, false),
                        new ColunaTexto("não ausentes", cheios, true)));
    }

    public static Tabela tabela_cabeca(Object t, Object... a) {
        Tabela x = tabArg(t);
        return x.tomar(faixaIdx(0, Math.min(x.n, nOpcional(a, 0, 5))));
    }

    public static Tabela tabela_cauda(Object t, Object... a) {
        Tabela x = tabArg(t);
        return x.tomar(faixaIdx(Math.max(0, x.n - nOpcional(a, 0, 5)), x.n));
    }

    public static Serie tabela_coluna(Object t, Object... a) {
        Tabela x = tabArg(t);
        String n = textoArg(argumento(a, 0));
        return new Serie(n, x.cols.get(x.pos(n)));
    }

    public static Serie tabela_obter(Object t, Object... a) {
        return tabela_coluna(t, a);
    }

    public static Map<String, Object> tabela_linha(Object t, Object... a) {
        Tabela x = tabArg(t);
        return x.linha(x.posicaoLinha(inteiroArg(argumento(a, 0))));
    }

    public static Map<String, Object> tabela_obterLinha(Object t, Object... a) {
        return tabela_linha(t, a);
    }

    public static List<Object> tabela_registros(Object t, Object... a) {
        Tabela x = tabArg(t);
        List<Object> r = new ArrayList<>();
        for (int i = 0; i < x.n; i++) {
            r.add(x.linha(i));
        }
        return r;
    }

    public static Map<String, Object> tabela_paraDicionario(Object t, Object... a) {
        Tabela x = tabArg(t);
        Map<String, Object> d = new LinkedHashMap<>();
        for (int c = 0; c < x.nomes.size(); c++) {
            d.put(x.nomes.get(c), new ArrayList<>(x.cols.get(c)));
        }
        return d;
    }

    public static Tabela tabela_selecionar(Object t, Object... a) {
        List<String> n = nomesDe(argumento(a, 0));
        return tabArg(t).selecionar(n == null ? List.of() : n);
    }

    public static Tabela tabela_fatiar(Object t, Object... a) {
        Tabela x = tabArg(t);
        long n = x.n;
        long ini = inteiroArg(argumento(a, 0));
        Object f = argumento(a, 1);
        ini = ini < 0 ? ini + n : ini;
        long ia = Math.max(0, Math.min(n, ini));
        long ib = n;
        if (f != null) {
            long fim = inteiroArg(f);
            fim = fim < 0 ? fim + n : fim;
            ib = Math.max(0, Math.min(n, fim));
        }
        if (ia > ib) {
            ib = ia;
        }
        return x.tomar(faixaIdx((int) ia, (int) ib));
    }

    public static Tabela tabela_filtrar(Object t, Object... a) {
        Tabela x = tabArg(t).copia();
        Object f = argumento(a, 0);
        List<Integer> idx = new ArrayList<>();
        for (int i = 0; i < x.n; i++) {
            if (chamarLogico(f, x.linha(i))) {
                idx.add(i);
            }
        }
        return x.tomar(idx);
    }

    public static Tabela tabela_ordenar(Object t, Object... a) {
        List<String> nomes = nomesDe(argumento(a, 0));
        if (nomes == null) {
            nomes = List.of();
        }
        Object d = argumento(a, 1);
        boolean[] dec = new boolean[nomes.size()];
        if (d instanceof Boolean b) {
            Arrays.fill(dec, b);
        } else if (d != null) {
            List<Object> vals = valoresDe(d);
            if (vals == null || vals.size() != nomes.size() || !vals.stream().allMatch(v -> v instanceof Boolean)) {
                throw new ErroDeTipo("decrescente precisa ser um lógico ou um vetor com " + nomes.size()
                        + " lógicos (um por coluna)");
            }
            for (int k = 0; k < dec.length; k++) {
                dec[k] = (Boolean) vals.get(k);
            }
        }
        Tabela x = tabArg(t);
        List<Integer> pos = new ArrayList<>();
        for (String n : nomes) {
            pos.add(x.pos(n));
        }
        List<Integer> idx = faixaIdx(0, x.n);
        idx.sort((i, j) -> {
            for (int k = 0; k < pos.size(); k++) {
                List<Object> c = x.cols.get(pos.get(k));
                int o = compararAusentes(c.get(i), c.get(j), dec[k]);
                if (o != 0) {
                    return o;
                }
            }
            return 0;
        });
        return x.tomar(idx);
    }

    public static Agrupamento tabela_agrupar(Object t, Object... a) {
        List<String> nomes = nomesDe(argumento(a, 0));
        return new Agrupamento(tabArg(t), nomes == null ? List.of() : nomes);
    }

    public static Tabela tabela_juntar(Object t, Object... a) {
        Tabela e = tabArg(t);
        Tabela o = tabArg(argumento(a, 0));
        List<String> chaves = nomesDe(argumento(a, 1));
        if (chaves == null) {
            chaves = List.of();
        }
        String como = argumento(a, 2) == null ? "interna" : textoArg(a[2]);
        List<Integer> pe = new ArrayList<>();
        List<Integer> pd = new ArrayList<>();
        for (String c : chaves) {
            pe.add(e.pos(c));
        }
        for (String c : chaves) {
            pd.add(o.pos(c));
        }
        boolean manterEsq;
        boolean manterDir;
        switch (texto_semAcentos(como).toLowerCase(Locale.ROOT)) {
            case "interna", "inner" -> {
                manterEsq = false;
                manterDir = false;
            }
            case "esquerda", "left" -> {
                manterEsq = true;
                manterDir = false;
            }
            case "direita", "right" -> {
                manterEsq = false;
                manterDir = true;
            }
            case "externa", "outer" -> {
                manterEsq = true;
                manterDir = true;
            }
            default -> throw new Erro("não conheço a junção \"" + como + "\"");
        }
        Map<String, List<Integer>> indice = new HashMap<>();
        for (int j = 0; j < o.n; j++) {
            String k = chaveLinhaDados(o, pd, j);
            if (k != null) {
                indice.computeIfAbsent(k, z -> new ArrayList<>()).add(j);
            }
        }
        List<Integer> restoE = new ArrayList<>();
        for (int i = 0; i < e.nomes.size(); i++) {
            if (!pe.contains(i)) {
                restoE.add(i);
            }
        }
        List<Integer> restoD = new ArrayList<>();
        for (int i = 0; i < o.nomes.size(); i++) {
            if (!pd.contains(i)) {
                restoD.add(i);
            }
        }
        List<String> nomes = new ArrayList<>(chaves);
        for (int i : restoE) {
            String n = e.nomes.get(i);
            nomes.add(o.posicao(n) >= 0 && !chaves.contains(n) ? n + "_x" : n);
        }
        for (int i : restoD) {
            String n = o.nomes.get(i);
            nomes.add(e.posicao(n) >= 0 && !chaves.contains(n) ? n + "_y" : n);
        }
        Tabela r = Tabela.comNomes(nomes);
        boolean[] usadas = new boolean[o.n];
        for (int i = 0; i < e.n; i++) {
            String k = chaveLinhaDados(e, pe, i);
            List<Integer> js = k == null ? null : indice.get(k);
            if (js != null) {
                for (int j : js) {
                    usadas[j] = true;
                    r.acrescentarLinha(montarJuncao(e, o, pe, pd, restoE, restoD, i, j));
                }
            } else if (manterEsq) {
                r.acrescentarLinha(montarJuncao(e, o, pe, pd, restoE, restoD, i, -1));
            }
        }
        if (manterDir) {
            for (int j = 0; j < o.n; j++) {
                if (!usadas[j]) {
                    r.acrescentarLinha(montarJuncao(e, o, pe, pd, restoE, restoD, -1, j));
                }
            }
        }
        return r.normalizarTodas();
    }

    static String chaveLinhaDados(Tabela t, List<Integer> pos, int i) {
        List<Object> k = new ArrayList<>();
        for (int p : pos) {
            Object v = t.cols.get(p).get(i);
            if (v == null) {
                return null;
            }
            k.add(v);
        }
        return chaveComposta(k);
    }

    static List<Object> montarJuncao(Tabela e, Tabela o, List<Integer> pe, List<Integer> pd, List<Integer> restoE,
            List<Integer> restoD, int i, int j) {
        List<Object> l = new ArrayList<>();
        for (int k = 0; k < pe.size(); k++) {
            l.add(i >= 0 ? e.cols.get(pe.get(k)).get(i) : j >= 0 ? o.cols.get(pd.get(k)).get(j) : null);
        }
        for (int c : restoE) {
            l.add(i >= 0 ? e.cols.get(c).get(i) : null);
        }
        for (int c : restoD) {
            l.add(j >= 0 ? o.cols.get(c).get(j) : null);
        }
        return l;
    }

    public static Tabela tabela_novaColuna(Object t, Object... a) {
        String nome = textoArg(argumento(a, 0));
        Object v = argumento(a, 1);
        Tabela x = tabArg(t).copia();
        List<Object> vals;
        if (ehFuncaoDados(v)) {
            vals = new ArrayList<>();
            for (int i = 0; i < x.n; i++) {
                vals.add(chamarValor(v, x.linha(i)));
            }
        } else {
            vals = valoresColuna(x, v);
        }
        x.porColuna(nome, vals);
        return x;
    }

    public static Tabela tabela_removerColunas(Object t, Object... a) {
        Tabela x = tabArg(t);
        List<String> nomes = nomesDe(argumento(a, 0));
        if (nomes == null) {
            nomes = List.of();
        }
        for (String n : nomes) {
            x.pos(n);
        }
        List<String> ficam = new ArrayList<>();
        for (String n : x.nomes) {
            if (!nomes.contains(n)) {
                ficam.add(n);
            }
        }
        return x.selecionar(ficam);
    }

    public static Tabela tabela_renomear(Object t, Object... a) {
        Tabela x = tabArg(t);
        Object d = argumento(a, 0);
        if (!(d instanceof Map<?, ?> m)) {
            throw new ErroDeTipo("esperava dicionário, mas recebeu " + tipoDe(d));
        }
        Tabela r = x.copia();
        for (Map.Entry<?, ?> e : m.entrySet()) {
            r.nomes.set(x.pos(nomeChave(e.getKey())), nomeChave(e.getValue()));
        }
        return r;
    }

    public static Map<String, Object> tabela_contarAusentes(Object t, Object... a) {
        Tabela x = tabArg(t);
        Map<String, Object> d = new LinkedHashMap<>();
        for (int c = 0; c < x.nomes.size(); c++) {
            d.put(x.nomes.get(c), (long) (x.n - presentes(x.cols.get(c)).size()));
        }
        return d;
    }

    public static Tabela tabela_removerAusentes(Object t, Object... a) {
        Tabela x = tabArg(t);
        List<String> nomes = nomesDe(argumento(a, 0));
        List<Integer> pos = new ArrayList<>();
        if (nomes == null) {
            pos = faixaIdx(0, x.nomes.size());
        } else {
            for (String n : nomes) {
                pos.add(x.pos(n));
            }
        }
        List<Integer> idx = new ArrayList<>();
        for (int i = 0; i < x.n; i++) {
            boolean falta = false;
            for (int p : pos) {
                falta |= x.cols.get(p).get(i) == null;
            }
            if (!falta) {
                idx.add(i);
            }
        }
        return x.tomar(idx);
    }

    public static Tabela tabela_preencherAusentes(Object t, Object... a) {
        Tabela x = tabArg(t);
        Object v = numDados(argumento(a, 0));
        Tabela r = x.copia();
        if (v instanceof Map<?, ?> m) {
            for (Map.Entry<?, ?> e : m.entrySet()) {
                List<Object> c = r.cols.get(x.pos(nomeChave(e.getKey())));
                Object novo = numDados(e.getValue());
                c.replaceAll(z -> z == null ? novo : z);
            }
        } else {
            for (List<Object> c : r.cols) {
                c.replaceAll(z -> z == null ? v : z);
            }
        }
        return r.normalizarTodas();
    }

    public static Tabela tabela_descrever(Object t, Object... a) {
        Tabela x = tabArg(t);
        List<Integer> numericas = new ArrayList<>();
        for (int i = 0; i < x.nomes.size(); i++) {
            if (numericaDados(x.cols.get(i))) {
                numericas.add(i);
            }
        }
        Tabela r = new Tabela();
        if (numericas.isEmpty()) {
            r.porColuna("estatística", new ArrayList<>(List.of("contagem", "distintos", "mais comum", "frequência")));
            for (int c = 0; c < x.nomes.size(); c++) {
                List<Object> pres = presentes(x.cols.get(c));
                List<String> ks = new ArrayList<>();
                List<Object> vs = new ArrayList<>();
                List<Long> ns = new ArrayList<>();
                for (Object v : pres) {
                    String k = chaveDados(v);
                    int p = ks.indexOf(k);
                    if (p >= 0) {
                        ns.set(p, ns.get(p) + 1);
                    } else {
                        ks.add(k);
                        vs.add(v);
                        ns.add(1L);
                    }
                }
                Object mais = null;
                Object freq = null;
                if (!ns.isEmpty()) {
                    long m = Collections.max(ns);
                    mais = vs.get(ns.indexOf(m));
                    freq = m;
                }
                List<Object> col = new ArrayList<>();
                col.add((long) pres.size());
                col.add((long) ks.size());
                col.add(mais);
                col.add(freq);
                r.porColuna(x.nomes.get(c), col);
            }
            return r;
        }
        r.porColuna("estatística", new ArrayList<>(
                List.of("contagem", "média", "desvio padrão", "mínimo", "25%", "50%", "75%", "máximo")));
        for (int i : numericas) {
            List<Double> v = numerosDados(x.cols.get(i), "descrever");
            List<Object> col = new ArrayList<>();
            col.add((double) v.size());
            col.add(mediaDados(v));
            col.add(desvioDados(v));
            col.add(quantilDados(v, 0.0));
            col.add(quantilDados(v, 0.25));
            col.add(quantilDados(v, 0.5));
            col.add(quantilDados(v, 0.75));
            col.add(quantilDados(v, 1.0));
            r.porColuna(x.nomes.get(i), col);
        }
        return r;
    }

    public static Tabela tabela_dinamica(Object t, Object... a) {
        Tabela x = tabArg(t);
        String indice = textoArg(argumento(a, 0));
        String colunas = textoArg(argumento(a, 1));
        String valores = textoArg(argumento(a, 2));
        Object regra = argumento(a, 3) == null ? "soma" : a[3];
        int pi = x.pos(indice);
        int pc = x.pos(colunas);
        int pv = x.pos(valores);
        List<String> kl = new ArrayList<>();
        List<Object> vl = new ArrayList<>();
        for (Object v : x.cols.get(pi)) {
            if (!kl.contains(chaveDados(v))) {
                kl.add(chaveDados(v));
                vl.add(v);
            }
        }
        List<String> kc = new ArrayList<>();
        List<Object> vc = new ArrayList<>();
        for (Object v : x.cols.get(pc)) {
            if (!kc.contains(chaveDados(v))) {
                kc.add(chaveDados(v));
                vc.add(v);
            }
        }
        boolean contagem = regra instanceof String s && texto_semAcentos(s).toLowerCase(Locale.ROOT).equals("contagem");
        Tabela r = new Tabela();
        r.porColuna(indice, vl);
        for (int c = 0; c < kc.size(); c++) {
            List<Object> vals = new ArrayList<>();
            for (String l : kl) {
                List<Object> grupo = new ArrayList<>();
                for (int i = 0; i < x.n; i++) {
                    if (chaveDados(x.cols.get(pi).get(i)).equals(l) && chaveDados(x.cols.get(pc).get(i)).equals(kc.get(c))) {
                        grupo.add(x.cols.get(pv).get(i));
                    }
                }
                vals.add(grupo.isEmpty() && !contagem ? null : agregarDados(regra, grupo));
            }
            r.porColuna(nomeChave(vc.get(c)), vals);
        }
        return r;
    }

    public static Tabela tabela_amostra(Object t, Object... a) {
        Tabela x = tabArg(t);
        long n = inteiroArg(argumento(a, 0));
        if (n < 0 || n > x.n) {
            throw new Erro("não dá para sortear " + n + " linhas de uma tabela com " + x.n);
        }
        List<Integer> idx = faixaIdx(0, x.n);
        for (int i = 0; i < n; i++) {
            int j = i + sorteio.nextInt(x.n - i);
            Collections.swap(idx, i, j);
        }
        return x.tomar(new ArrayList<>(idx.subList(0, (int) n)));
    }

    public static Tabela tabela_copiar(Object t, Object... a) {
        return tabArg(t).copia();
    }

    public static String tabela_paraTexto(Object t, Object... a) {
        return renderizarTab(tabArg(t), true);
    }

    public static void tabela_mostrar(Object t, Object... a) {
        System.out.print(renderizarTab(tabArg(t), true) + "\n");
    }

    public static String tabela_paraCsv(Object t, Object... a) {
        return paraCsvDados(tabArg(t), separadorFmt(a, 0));
    }

    public static void tabela_salvarCsv(Object t, Object... a) {
        String c = textoArg(argumento(a, 0));
        gravarArquivo(c, paraCsvDados(tabArg(t), separadorFmt(a, 1)), false);
    }

    public static String tabela_paraJson(Object t, Object... a) {
        return paraJsonDados(tabArg(t));
    }

    public static void tabela_salvarJson(Object t, Object... a) {
        String c = textoArg(argumento(a, 0));
        gravarArquivo(c, paraJsonDados(tabArg(t)), false);
    }

    // métodos da série

    static Serie serieArg(Object v) {
        if (v instanceof Serie s) {
            return s;
        }
        throw new ErroDeTipo("esperava série, mas recebeu " + tipoDe(v));
    }

    public static String serie_nome(Object s, Object... a) {
        return serieArg(s).nome;
    }

    public static String serie_tipo(Object s, Object... a) {
        return tipoColuna(serieArg(s).vals);
    }

    public static long serie_tamanho(Object s, Object... a) {
        return serieArg(s).vals.size();
    }

    public static List<Object> serie_valores(Object s, Object... a) {
        return new ArrayList<>(serieArg(s).vals);
    }

    public static List<Object> serie_paraVetor(Object s, Object... a) {
        return serie_valores(s, a);
    }

    public static Object serie_obter(Object s, Object... a) {
        Serie x = serieArg(s);
        return x.vals.get(x.posicao(inteiroArg(argumento(a, 0))));
    }

    public static long serie_contagem(Object s, Object... a) {
        return presentes(serieArg(s).vals).size();
    }

    public static Object serie_soma(Object s, Object... a) {
        Serie x = serieArg(s);
        numerosDados(x.vals, "a soma");
        return somarDados(presentes(x.vals));
    }

    public static Double serie_media(Object s, Object... a) {
        return mediaDados(numerosDados(serieArg(s).vals, "a média"));
    }

    public static Double serie_mediana(Object s, Object... a) {
        return quantilDados(numerosDados(serieArg(s).vals, "a mediana"), 0.5);
    }

    public static Double serie_variancia(Object s, Object... a) {
        return varianciaDados(numerosDados(serieArg(s).vals, "a variância"));
    }

    public static Double serie_desvioPadrao(Object s, Object... a) {
        return desvioDados(numerosDados(serieArg(s).vals, "o desvio padrão"));
    }

    public static Double serie_quantil(Object s, Object... a) {
        Object qv = numDados(argumento(a, 0));
        double q;
        if (qv instanceof Double d) {
            q = d;
        } else if (qv instanceof Long l) {
            q = l;
        } else {
            throw new ErroDeTipo("esperava real, mas recebeu " + tipoDe(qv));
        }
        if (!(q >= 0.0 && q <= 1.0)) {
            throw new Erro("o quantil vai de 0 a 1 (recebeu " + texto(q) + ")");
        }
        return quantilDados(numerosDados(serieArg(s).vals, "o quantil"), q);
    }

    public static Object serie_minimo(Object s, Object... a) {
        return extremoDados(serieArg(s).vals, false);
    }

    public static Object serie_maximo(Object s, Object... a) {
        return extremoDados(serieArg(s).vals, true);
    }

    public static List<Object> serie_unicos(Object s, Object... a) {
        List<String> vistos = new ArrayList<>();
        List<Object> r = new ArrayList<>();
        for (Object v : serieArg(s).vals) {
            String k = chaveDados(v);
            if (!vistos.contains(k)) {
                vistos.add(k);
                r.add(v);
            }
        }
        return r;
    }

    public static List<Object> serie_contarValores(Object s, Object... a) {
        List<String> ks = new ArrayList<>();
        List<Object> vs = new ArrayList<>();
        List<Long> ns = new ArrayList<>();
        for (Object v : presentes(serieArg(s).vals)) {
            String k = chaveDados(v);
            int p = ks.indexOf(k);
            if (p >= 0) {
                ns.set(p, ns.get(p) + 1);
            } else {
                ks.add(k);
                vs.add(v);
                ns.add(1L);
            }
        }
        List<Integer> ordem = faixaIdx(0, ks.size());
        ordem.sort((i, j) -> Long.compare(ns.get(j), ns.get(i)));
        List<Object> r = new ArrayList<>();
        for (int i : ordem) {
            r.add(tupla(vs.get(i), ns.get(i)));
        }
        return r;
    }

    public static long serie_contarAusentes(Object s, Object... a) {
        Serie x = serieArg(s);
        return x.vals.size() - presentes(x.vals).size();
    }

    public static Serie serie_removerAusentes(Object s, Object... a) {
        Serie x = serieArg(s);
        return new Serie(x.nome, presentes(x.vals));
    }

    public static Serie serie_preencherAusentes(Object s, Object... a) {
        Serie x = serieArg(s);
        Object v = numDados(argumento(a, 0));
        List<Object> r = new ArrayList<>(x.vals);
        r.replaceAll(z -> z == null ? v : z);
        return new Serie(x.nome, r);
    }

    public static Serie serie_mapear(Object s, Object... a) {
        Serie x = serieArg(s);
        Object f = argumento(a, 0);
        List<Object> r = new ArrayList<>();
        for (Object v : x.vals) {
            r.add(chamarValor(f, v));
        }
        return new Serie(x.nome, r);
    }

    public static Serie serie_filtrar(Object s, Object... a) {
        Serie x = serieArg(s);
        Object f = argumento(a, 0);
        List<Object> r = new ArrayList<>();
        for (Object v : x.vals) {
            if (chamarLogico(f, v)) {
                r.add(v);
            }
        }
        return new Serie(x.nome, r);
    }

    public static Serie serie_ordenar(Object s, Object... a) {
        Serie x = serieArg(s);
        boolean dec = Boolean.TRUE.equals(argumento(a, 0));
        return new Serie(x.nome, ordenarDados(x.vals, (p, q) -> compararAusentes(p, q, dec)));
    }

    public static Serie serie_cabeca(Object s, Object... a) {
        Serie x = serieArg(s);
        int n = Math.min(nOpcional(a, 0, 5), x.vals.size());
        return new Serie(x.nome, new ArrayList<>(x.vals.subList(0, n)));
    }

    public static Serie serie_cauda(Object s, Object... a) {
        Serie x = serieArg(s);
        int n = Math.min(nOpcional(a, 0, 5), x.vals.size());
        return new Serie(x.nome, new ArrayList<>(x.vals.subList(x.vals.size() - n, x.vals.size())));
    }

    public static Map<String, Object> serie_descrever(Object s, Object... a) {
        Serie x = serieArg(s);
        Map<String, Object> d = new LinkedHashMap<>();
        if (!numericaDados(x.vals)) {
            d.put("contagem", (long) presentes(x.vals).size());
            d.put("mínimo", extremoDados(x.vals, false));
            d.put("máximo", extremoDados(x.vals, true));
            return d;
        }
        List<Double> v = numerosDados(x.vals, "descrever");
        d.put("contagem", (long) v.size());
        d.put("média", mediaDados(v));
        d.put("desvio padrão", desvioDados(v));
        d.put("mínimo", quantilDados(v, 0.0));
        d.put("25%", quantilDados(v, 0.25));
        d.put("50%", quantilDados(v, 0.5));
        d.put("75%", quantilDados(v, 0.75));
        d.put("máximo", quantilDados(v, 1.0));
        return d;
    }

    public static String serie_paraTexto(Object s, Object... a) {
        return renderizarSerie(serieArg(s), true);
    }

    // métodos do agrupamento

    static Agrupamento grupoArg(Object v) {
        if (v instanceof Agrupamento g) {
            return g;
        }
        throw new ErroDeTipo("esperava agrupamento, mas recebeu " + tipoDe(v));
    }

    public static Tabela agrupamento_soma(Object g, Object... a) {
        return grupoArg(g).emTodas("soma", true);
    }

    public static Tabela agrupamento_media(Object g, Object... a) {
        return grupoArg(g).emTodas("média", true);
    }

    public static Tabela agrupamento_mediana(Object g, Object... a) {
        return grupoArg(g).emTodas("mediana", true);
    }

    public static Tabela agrupamento_minimo(Object g, Object... a) {
        return grupoArg(g).emTodas("mínimo", false);
    }

    public static Tabela agrupamento_maximo(Object g, Object... a) {
        return grupoArg(g).emTodas("máximo", false);
    }

    public static Tabela agrupamento_contagem(Object g, Object... a) {
        Agrupamento x = grupoArg(g);
        Tabela t = x.base();
        List<Object> ns = new ArrayList<>();
        for (List<Integer> l : x.linhasGrupo) {
            ns.add((long) l.size());
        }
        t.porColuna("contagem", ns);
        return t;
    }

    public static Tabela agrupamento_agregar(Object g, Object... a) {
        Agrupamento x = grupoArg(g);
        Object d = argumento(a, 0);
        if (!(d instanceof Map<?, ?> m)) {
            throw new ErroDeTipo("esperava dicionário, mas recebeu " + tipoDe(d));
        }
        List<Object[]> regras = new ArrayList<>();
        for (Map.Entry<?, ?> e : m.entrySet()) {
            String col = nomeChave(e.getKey());
            int p = x.tab.pos(col);
            Object v = e.getValue();
            if (v instanceof List<?> || v instanceof Tupla) {
                List<Object> lista = valoresDe(v);
                boolean varias = lista.size() > 1;
                for (Object r : lista) {
                    regras.add(new Object[] { p, r, varias ? col + "_" + nomeRegra(r) : col });
                }
            } else {
                regras.add(new Object[] { p, v, col });
            }
        }
        return x.aplicar(regras);
    }

    public static long agrupamento_tamanho(Object g, Object... a) {
        return grupoArg(g).chavesGrupo.size();
    }

    public static List<Object> agrupamento_chaves(Object g, Object... a) {
        List<Object> r = new ArrayList<>();
        for (List<Object> k : grupoArg(g).chavesGrupo) {
            r.add(k.size() == 1 ? k.get(0) : tupla(k));
        }
        return r;
    }

    public static Tabela agrupamento_grupo(Object g, Object... a) {
        Agrupamento x = grupoArg(g);
        Object k = numDados(argumento(a, 0));
        String alvo = k instanceof Tupla t && x.chaves.size() > 1 ? chaveComposta(valoresDe(t))
                : chaveComposta(Collections.singletonList(k));
        for (int i = 0; i < x.chavesGrupo.size(); i++) {
            if (chaveComposta(x.chavesGrupo.get(i)).equals(alvo)) {
                return x.tab.tomar(x.linhasGrupo.get(i));
            }
        }
        throw new ErroDeChave("não há o grupo " + exibir(k, true, new IdentityHashMap<>()));
    }


    // ----- imagens -------------------------------------------------------------------

    static final int PRETO_PX = px(0, 0, 0, 255);
    static final int BRANCO_PX = px(255, 255, 255, 255);
    static final String[] NOMES_CORES = {"preto", "branco", "vermelho", "verde", "azul", "amarelo", "ciano", "magenta",
        "laranja", "roxo", "rosa", "marrom", "cinza", "cinzaClaro", "cinzaEscuro", "verdeEscuro", "verdeClaro",
        "vermelhoEscuro", "azulEscuro", "azulClaro", "azulMarinho", "violeta", "anil", "lilás", "turquesa", "dourado",
        "prata", "bege", "creme", "vinho", "oliva", "salmão", "transparente"};
    static final int[] VALORES_CORES = {px(0, 0, 0, 255), px(255, 255, 255, 255), px(255, 0, 0, 255), px(0, 255, 0, 255),
        px(0, 0, 255, 255), px(255, 255, 0, 255), px(0, 255, 255, 255), px(255, 0, 255, 255), px(255, 165, 0, 255),
        px(128, 0, 128, 255), px(255, 192, 203, 255), px(139, 69, 19, 255), px(128, 128, 128, 255),
        px(211, 211, 211, 255), px(64, 64, 64, 255), px(0, 100, 0, 255), px(144, 238, 144, 255), px(139, 0, 0, 255),
        px(0, 0, 139, 255), px(173, 216, 230, 255), px(0, 0, 128, 255), px(238, 130, 238, 255), px(75, 0, 130, 255),
        px(200, 162, 200, 255), px(64, 224, 208, 255), px(255, 215, 0, 255), px(192, 192, 192, 255),
        px(245, 245, 220, 255), px(255, 253, 208, 255), px(128, 0, 32, 255), px(128, 128, 0, 255),
        px(250, 128, 114, 255), px(0, 0, 0, 0)};

    static int px(int r, int g, int b, int a) {
        return (r << 24) | (g << 16) | (b << 8) | a;
    }

    static int pxR(int c) {
        return c >>> 24;
    }

    static int pxG(int c) {
        return (c >>> 16) & 255;
    }

    static int pxB(int c) {
        return (c >>> 8) & 255;
    }

    static int pxA(int c) {
        return c & 255;
    }

    static int canal255(double v) {
        return (int) Math.max(0, Math.min(255, arredondarLonge(v)));
    }

    static String normalizarNomeCor(String n) {
        String s = texto_semAcentos(n);
        StringBuilder r = new StringBuilder();
        s.codePoints().forEach(c -> {
            if (!Character.isWhitespace(c) && c != '_' && c != '-') {
                r.append(new String(Character.toChars(c)).toLowerCase(Locale.ROOT));
            }
        });
        return r.toString();
    }

    static Integer corPorNome(String n) {
        String alvo = normalizarNomeCor(n);
        for (int i = 0; i < NOMES_CORES.length; i++) {
            if (normalizarNomeCor(NOMES_CORES[i]).equals(alvo)) return VALORES_CORES[i];
        }
        return null;
    }

    static Integer corHex(String t) {
        if (!t.startsWith("#")) return null;
        String h = t.substring(1);
        for (int i = 0; i < h.length(); i++) {
            if (Character.digit(h.charAt(i), 16) < 0) return null;
        }
        try {
            return switch (h.length()) {
                case 3 -> px(Integer.parseInt(h.substring(0, 1), 16) * 17, Integer.parseInt(h.substring(1, 2), 16) * 17,
                    Integer.parseInt(h.substring(2, 3), 16) * 17, 255);
                case 6 -> px(Integer.parseInt(h.substring(0, 2), 16), Integer.parseInt(h.substring(2, 4), 16),
                    Integer.parseInt(h.substring(4, 6), 16), 255);
                case 8 -> px(Integer.parseInt(h.substring(0, 2), 16), Integer.parseInt(h.substring(2, 4), 16),
                    Integer.parseInt(h.substring(4, 6), 16), Integer.parseInt(h.substring(6, 8), 16));
                default -> null;
            };
        } catch (NumberFormatException e) {
            return null;
        }
    }

    static Integer canalCor(Object v) {
        if (v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte) {
            return (int) Math.max(0, Math.min(255, ((Number) v).longValue()));
        }
        if (v instanceof Double d && Double.isFinite(d)) return canal255(d);
        return null;
    }

    static ErroDeTipo erroCor(Object v) {
        return new ErroDeTipo(exibir(v, true, new IdentityHashMap<>()) + " não é uma cor");
    }

    /** Uma cor de um valor: nome, "#rrggbb", tupla ou vetor (r, g, b[, a]), número (cinza) ou cor. */
    static int corDe(Object v) {
        if (v instanceof String t) {
            Integer c = corPorNome(t);
            if (c == null) c = corHex(t);
            if (c == null) throw erroCor(v);
            return c;
        }
        if (v instanceof Number && !(v instanceof BigInteger) && !(v instanceof BigDecimal)) {
            Integer g = canalCor(v);
            if (g == null) throw erroCor(v);
            return px(g, g, g, 255);
        }
        if (v instanceof Tupla t) return canaisCor(t.itens(), v);
        if (v instanceof List<?> l) return canaisCor(new ArrayList<>(l), v);
        if (v instanceof Cor c) return c.c;
        throw erroCor(v);
    }

    static int canaisCor(List<?> itens, Object v) {
        if (itens.size() != 3 && itens.size() != 4) throw erroCor(v);
        int[] c = {0, 0, 0, 255};
        for (int i = 0; i < itens.size(); i++) {
            Integer k = canalCor(itens.get(i));
            if (k == null) throw erroCor(v);
            c[i] = k;
        }
        return px(c[0], c[1], c[2], c[3]);
    }

    static int corArg(Object[] a, int i, int padrao) {
        Object v = argumento(a, i);
        return v == null ? padrao : corDe(v);
    }

    /** Uma cor de `imagens.cor`. */
    static final class Cor implements Nativo {
        final int c;

        Cor(int c) {
            this.c = c;
        }

        public String tipoGandr() {
            return "cor";
        }

        @Override
        public String toString() {
            if (pxA(c) == 255) return "rgb(" + pxR(c) + ", " + pxG(c) + ", " + pxB(c) + ")";
            return "rgba(" + pxR(c) + ", " + pxG(c) + ", " + pxB(c) + ", " + pxA(c) + ")";
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Cor x && x.c == c;
        }

        @Override
        public int hashCode() {
            return c;
        }
    }

    static int luminancia(int c) {
        return (int) arredondarLonge(0.299 * pxR(c) + 0.587 * pxG(c) + 0.114 * pxB(c));
    }

    static int misturarCor(int a, int b, double t) {
        double k = Math.max(0, Math.min(1, t));
        int[] r = new int[4];
        for (int i = 0; i < 4; i++) {
            int x = (a >>> (24 - 8 * i)) & 255, y = (b >>> (24 - 8 * i)) & 255;
            r[i] = (int) arredondarLonge(x + (y - x) * k);
        }
        return px(r[0], r[1], r[2], r[3]);
    }

    /** `topo` sobre `fundo`, pela transparência de `topo`. */
    static int comporCor(int fundo, int topo) {
        if (pxA(topo) == 255) return topo;
        if (pxA(topo) == 0) return fundo;
        double at = pxA(topo) / 255.0, af = pxA(fundo) / 255.0;
        double ar = at + af * (1.0 - at);
        int[] r = new int[3];
        for (int i = 0; i < 3; i++) {
            int t = (topo >>> (24 - 8 * i)) & 255, f = (fundo >>> (24 - 8 * i)) & 255;
            r[i] = (int) arredondarLonge((t * at + f * af * (1.0 - at)) / ar);
        }
        return px(r[0], r[1], r[2], (int) arredondarLonge(ar * 255.0));
    }

    static String hexDe(int c) {
        return String.format("#%02x%02x%02x", pxR(c), pxG(c), pxB(c));
    }

    static Erro erroImagem(String m) {
        return new Erro(m);
    }

    /** A imagem: pixels RGBA, linha por linha. */
    static final class Imagem implements Nativo {
        int l;
        int a;
        int[] px;
        String formato = "nova";
        int maximo = 255;

        Imagem(int l, int a, int[] px) {
            this.l = l;
            this.a = a;
            this.px = px;
        }

        static Imagem nova(long l, long a, int cor) {
            if (l <= 0 || a <= 0 || l * a > GandrPng.MAIOR_IMAGEM || l > GandrPng.MAIOR_IMAGEM || a > GandrPng.MAIOR_IMAGEM) {
                throw erroImagem("tamanho de imagem impossível: " + l + " x " + a
                    + " (os dois lados precisam ser maiores que zero)");
            }
            int[] p = new int[(int) (l * a)];
            Arrays.fill(p, cor);
            return new Imagem((int) l, (int) a, p);
        }

        public String tipoGandr() {
            return "imagem";
        }

        @Override
        public String toString() {
            return "<imagem " + l + "x" + a + ">";
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Imagem x && x.l == l && x.a == a && Arrays.equals(x.px, px);
        }

        @Override
        public int hashCode() {
            return Arrays.hashCode(px) * 31 + l;
        }

        Imagem comPixels(int nl, int na, int[] p) {
            Imagem r = new Imagem(nl, na, p);
            r.formato = formato;
            r.maximo = maximo;
            return r;
        }

        Imagem copia() {
            return comPixels(l, a, px.clone());
        }

        int get(int x, int y) {
            return px[y * l + x];
        }

        boolean dentro(long x, long y) {
            return x >= 0 && y >= 0 && x < l && y < a;
        }

        void pintar(long x, long y, int c) {
            if (dentro(x, y)) px[(int) y * l + (int) x] = c;
        }

        void misturar(long x, long y, int c) {
            if (dentro(x, y)) {
                int i = (int) y * l + (int) x;
                px[i] = comporCor(px[i], c);
            }
        }

        Imagem mapear(java.util.function.IntUnaryOperator f) {
            int[] p = new int[px.length];
            for (int i = 0; i < p.length; i++) p[i] = f.applyAsInt(px[i]);
            return comPixels(l, a, p);
        }

        int borda(long x, long y) {
            int xx = (int) Math.max(0, Math.min(l - 1, x));
            int yy = (int) Math.max(0, Math.min(a - 1, y));
            return get(xx, yy);
        }

        Imagem convoluir(double[][] k) {
            int kh = k.length, kw = k[0].length;
            int[] p = new int[px.length];
            for (int y = 0; y < a; y++) {
                for (int x = 0; x < l; x++) {
                    double s0 = 0, s1 = 0, s2 = 0;
                    for (int j = 0; j < kh; j++) {
                        for (int i = 0; i < kw; i++) {
                            int c = borda(x + i - kw / 2, y + j - kh / 2);
                            double peso = k[j][i];
                            s0 += peso * pxR(c);
                            s1 += peso * pxG(c);
                            s2 += peso * pxB(c);
                        }
                    }
                    p[y * l + x] = px(canal255(s0), canal255(s1), canal255(s2), pxA(get(x, y)));
                }
            }
            return comPixels(l, a, p);
        }

        Imagem sobel() {
            double[] lum = new double[px.length];
            for (int i = 0; i < px.length; i++) lum[i] = luminancia(px[i]);
            int[] p = new int[px.length];
            for (int y = 0; y < a; y++) {
                for (int x = 0; x < l; x++) {
                    double gx = -g(lum, x - 1, y - 1) - 2.0 * g(lum, x - 1, y) - g(lum, x - 1, y + 1)
                        + g(lum, x + 1, y - 1) + 2.0 * g(lum, x + 1, y) + g(lum, x + 1, y + 1);
                    double gy = -g(lum, x - 1, y - 1) - 2.0 * g(lum, x, y - 1) - g(lum, x + 1, y - 1)
                        + g(lum, x - 1, y + 1) + 2.0 * g(lum, x, y + 1) + g(lum, x + 1, y + 1);
                    int v = canal255(Math.sqrt(gx * gx + gy * gy));
                    p[y * l + x] = px(v, v, v, 255);
                }
            }
            return comPixels(l, a, p);
        }

        private double g(double[] lum, int x, int y) {
            int xx = Math.max(0, Math.min(l - 1, x));
            int yy = Math.max(0, Math.min(a - 1, y));
            return lum[yy * l + xx];
        }

        Imagem redimensionar(long nl, long na, boolean bilinear) {
            Imagem r = nova(nl, na, PRETO_PX);
            r.formato = formato;
            r.maximo = maximo;
            double fx = (double) l / nl, fy = (double) a / na;
            for (int y = 0; y < na; y++) {
                for (int x = 0; x < nl; x++) {
                    int c;
                    if (bilinear) {
                        double sx = Math.max(0.0, (x + 0.5) * fx - 0.5);
                        double sy = Math.max(0.0, (y + 0.5) * fy - 0.5);
                        long x0 = (long) Math.floor(sx), y0 = (long) Math.floor(sy);
                        double tx = sx - x0, ty = sy - y0;
                        int p00 = borda(x0, y0), p10 = borda(x0 + 1, y0), p01 = borda(x0, y0 + 1), p11 = borda(x0 + 1, y0 + 1);
                        int[] k = new int[4];
                        for (int i = 0; i < 4; i++) {
                            int d = 24 - 8 * i;
                            double v = ((p00 >>> d) & 255) * (1.0 - tx) * (1.0 - ty) + ((p10 >>> d) & 255) * tx * (1.0 - ty)
                                + ((p01 >>> d) & 255) * (1.0 - tx) * ty + ((p11 >>> d) & 255) * tx * ty;
                            k[i] = canal255(v);
                        }
                        c = px(k[0], k[1], k[2], k[3]);
                    } else {
                        int sx = (int) Math.min((long) ((x + 0.5) * fx), l - 1);
                        int sy = (int) Math.min((long) ((y + 0.5) * fy), a - 1);
                        c = get(sx, sy);
                    }
                    r.px[(int) (y * nl + x)] = c;
                }
            }
            return r;
        }

        void linha(long x0, long y0, long x1, long y1, int c) {
            long dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0);
            long sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
            long x = x0, y = y0, erro = dx + dy;
            while (true) {
                pintar(x, y, c);
                if (x == x1 && y == y1) break;
                long e2 = 2 * erro;
                if (e2 >= dy) {
                    erro += dy;
                    x += sx;
                }
                if (e2 <= dx) {
                    erro += dx;
                    y += sy;
                }
            }
        }

        void circulo(long cx, long cy, long r, int c, boolean cheio) {
            if (r < 0) return;
            long x = r, y = 0, d = 1 - r;
            while (x >= y) {
                long[][] pares = {{x, y}, {y, x}};
                for (long[] p : pares) {
                    long pa = p[0], pb = p[1];
                    if (cheio) {
                        for (long xx = cx - pa; xx <= cx + pa; xx++) {
                            pintar(xx, cy + pb, c);
                            pintar(xx, cy - pb, c);
                        }
                    } else {
                        pintar(cx + pa, cy + pb, c);
                        pintar(cx - pa, cy + pb, c);
                        pintar(cx + pa, cy - pb, c);
                        pintar(cx - pa, cy - pb, c);
                    }
                }
                y++;
                if (d < 0) {
                    d += 2 * y + 1;
                } else {
                    x--;
                    d += 2 * (y - x) + 1;
                }
            }
        }

        void balde(long x, long y, int c) {
            if (!dentro(x, y)) return;
            int alvo = get((int) x, (int) y);
            if (alvo == c) return;
            ArrayDeque<int[]> fila = new ArrayDeque<>();
            fila.add(new int[] {(int) x, (int) y});
            px[(int) y * l + (int) x] = c;
            int[][] viz = {{-1, 0}, {1, 0}, {0, -1}, {0, 1}};
            while (!fila.isEmpty()) {
                int[] p = fila.poll();
                for (int[] v : viz) {
                    int nx = p[0] + v[0], ny = p[1] + v[1];
                    if (nx >= 0 && ny >= 0 && nx < l && ny < a && px[ny * l + nx] == alvo) {
                        px[ny * l + nx] = c;
                        fila.add(new int[] {nx, ny});
                    }
                }
            }
        }

        /** Preenche um polígono (par-ímpar, amostra no centro do pixel), compondo. */
        void poligono(double[][] pts, int c) {
            if (pts.length < 3) return;
            double mn = Double.POSITIVE_INFINITY, mx = Double.NEGATIVE_INFINITY;
            for (double[] p : pts) {
                mn = Math.min(mn, p[1]);
                mx = Math.max(mx, p[1]);
            }
            long ymin = (long) Math.max(0.0, Math.floor(mn));
            long ymax = (long) Math.min((double) a, Math.ceil(mx));
            double[] xs = new double[pts.length];
            for (long y = ymin; y < ymax; y++) {
                double yc = y + 0.5;
                int n = 0;
                for (int i = 0; i < pts.length; i++) {
                    double[] pa = pts[i], pb = pts[(i + 1) % pts.length];
                    if ((pa[1] <= yc) != (pb[1] <= yc)) {
                        xs[n++] = pa[0] + (yc - pa[1]) / (pb[1] - pa[1]) * (pb[0] - pa[0]);
                    }
                }
                Arrays.sort(xs, 0, n);
                for (int k = 0; k + 1 < n; k += 2) {
                    long ini = (long) Math.max(0.0, Math.ceil(xs[k] - 0.5));
                    long fim = (long) Math.min(l - 1.0, Math.floor(xs[k + 1] - 0.5));
                    for (long x = ini; x <= fim; x++) misturar(x, y, c);
                }
            }
        }

        void linhaGrossa(double ax, double ay, double bx, double by, double largura, int c) {
            double dx = bx - ax, dy = by - ay;
            double n = Math.sqrt(dx * dx + dy * dy);
            double m = Math.max(largura / 2.0, 0.5);
            if (n < 1e-9) {
                disco(ax, ay, m, c);
                return;
            }
            double qx = -dy / n * m, qy = dx / n * m;
            poligono(new double[][] {{ax + qx, ay + qy}, {bx + qx, by + qy}, {bx - qx, by - qy}, {ax - qx, ay - qy}}, c);
        }

        void disco(double cx, double cy, double r, int c) {
            double[][] pts = new double[32][];
            for (int i = 0; i < 32; i++) {
                double t = i / 32.0 * (2 * Math.PI);
                pts[i] = new double[] {cx + r * Math.cos(t), cy + r * Math.sin(t)};
            }
            poligono(pts, c);
        }

        byte[] rgba() {
            byte[] b = new byte[px.length * 4];
            for (int i = 0; i < px.length; i++) {
                b[4 * i] = (byte) pxR(px[i]);
                b[4 * i + 1] = (byte) pxG(px[i]);
                b[4 * i + 2] = (byte) pxB(px[i]);
                b[4 * i + 3] = (byte) pxA(px[i]);
            }
            return b;
        }

        byte[] png() {
            return GandrPng.codificar(l, a, rgba());
        }

        String svg() {
            int escala = Math.max(1, Math.min(16, 256 / Math.max(l, a)));
            int sl = l * escala, sa = a * escala;
            return "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"" + sl + "\" height=\"" + sa + "\" viewBox=\"0 0 "
                + sl + " " + sa + "\"><image width=\"" + sl + "\" height=\"" + sa
                + "\" style=\"image-rendering:pixelated\" href=\"data:image/png;base64," + GandrPng.base64(png())
                + "\"/></svg>";
        }
    }

    // Netpbm

    static final class LeitorPbm {
        final byte[] b;
        int pos;

        LeitorPbm(byte[] b, int pos) {
            this.b = b;
            this.pos = pos;
        }

        static boolean espaco(int c) {
            return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == 0x0C;
        }

        void espacos() {
            while (pos < b.length) {
                if (b[pos] == '#') {
                    while (pos < b.length && b[pos] != '\n') pos++;
                } else if (espaco(b[pos])) {
                    pos++;
                } else {
                    break;
                }
            }
        }

        long numero(String oQue) throws GandrPng.Falha {
            espacos();
            int ini = pos;
            while (pos < b.length && b[pos] >= '0' && b[pos] <= '9') pos++;
            if (ini == pos) {
                if (pos >= b.length) throw new GandrPng.Falha("o texto acabou antes de " + oQue);
                throw new GandrPng.Falha("esperava um número (" + oQue + "), mas achou \"" + caractereDe(b, pos) + "\"");
            }
            try {
                long v = Long.parseLong(new String(b, ini, pos - ini, StandardCharsets.US_ASCII));
                if (v > 0xFFFFFFFFL) throw new NumberFormatException();
                return v;
            } catch (NumberFormatException e) {
                throw new GandrPng.Falha("número grande demais (" + oQue + ")");
            }
        }

        int bit() throws GandrPng.Falha {
            espacos();
            if (pos >= b.length) throw new GandrPng.Falha("faltam pixels: o texto acabou antes");
            if (b[pos] == '0') {
                pos++;
                return 0;
            }
            if (b[pos] == '1') {
                pos++;
                return 1;
            }
            throw new GandrPng.Falha("esperava 0 ou 1, mas achou \"" + caractereDe(b, pos) + "\"");
        }
    }

    /** O byte como caractere, como o `as char` do Rust (Latin-1). */
    static String caractereDe(byte[] b, int pos) {
        return String.valueOf((char) (b[pos] & 0xFF));
    }

    static Imagem lerNetpbm(byte[] b) throws GandrPng.Falha {
        if (b.length < 2 || b[0] != 'P' || b[1] < '1' || b[1] > '6') {
            throw new GandrPng.Falha("o começo não é P1, P2, P3, P4, P5 nem P6 (nem a assinatura do PNG)");
        }
        int tipo = b[1] - '0';
        LeitorPbm r = new LeitorPbm(b, 2);
        long l = r.numero("a largura");
        long a = r.numero("a altura");
        long maximo = tipo == 1 || tipo == 4 ? 1 : r.numero("o valor máximo");
        if (maximo == 0 || maximo > 65535) throw new GandrPng.Falha("valor máximo " + maximo + " fora de 1 a 65535");
        if (l == 0 || a == 0 || l * a > GandrPng.MAIOR_IMAGEM) {
            throw new GandrPng.Falha("tamanho de imagem impossível: " + l + " x " + a);
        }
        String formato = tipo == 1 || tipo == 4 ? "pbm" : tipo == 2 || tipo == 5 ? "pgm" : "ppm";
        int canais = tipo == 3 || tipo == 6 ? 3 : 1;
        int n = (int) (l * a);
        int[] px = new int[n];
        if (tipo <= 3) {
            for (int p = 0; p < n; p++) {
                if (tipo == 1) {
                    px[p] = r.bit() == 1 ? PRETO_PX : BRANCO_PX;
                } else if (tipo == 2) {
                    int g = escalaPbm(r.numero("um pixel"), maximo);
                    px[p] = px(g, g, g, 255);
                } else {
                    int x = escalaPbm(r.numero("um pixel"), maximo);
                    int y = escalaPbm(r.numero("um pixel"), maximo);
                    int z = escalaPbm(r.numero("um pixel"), maximo);
                    px[p] = px(x, y, z, 255);
                }
            }
        } else {
            if (r.pos >= b.length || !LeitorPbm.espaco(b[r.pos])) {
                throw new GandrPng.Falha("falta o espaço entre o cabeçalho e os pixels");
            }
            int base = r.pos + 1;
            int resta = b.length - base;
            if (tipo == 4) {
                int porLinha = (int) ((l + 7) / 8);
                if (resta < (long) porLinha * a) throw new GandrPng.Falha("faltam pixels: o arquivo acabou antes");
                for (int y = 0; y < a; y++) {
                    for (int x = 0; x < l; x++) {
                        int byt = b[base + y * porLinha + x / 8] & 0xFF;
                        px[y * (int) l + x] = (byt & (0x80 >> (x % 8))) != 0 ? PRETO_PX : BRANCO_PX;
                    }
                }
            } else {
                int largo = maximo > 255 ? 2 : 1;
                if (resta < (long) n * canais * largo) throw new GandrPng.Falha("faltam pixels: o arquivo acabou antes");
                for (int p = 0; p < n; p++) {
                    if (canais == 1) {
                        int g = escalaPbm(amostraPbm(b, base, p, largo), maximo);
                        px[p] = px(g, g, g, 255);
                    } else {
                        px[p] = px(escalaPbm(amostraPbm(b, base, 3 * p, largo), maximo),
                            escalaPbm(amostraPbm(b, base, 3 * p + 1, largo), maximo),
                            escalaPbm(amostraPbm(b, base, 3 * p + 2, largo), maximo), 255);
                    }
                }
            }
        }
        Imagem img = new Imagem((int) l, (int) a, px);
        img.formato = formato;
        img.maximo = (int) maximo;
        return img;
    }

    static long amostraPbm(byte[] b, int base, int i, int largo) {
        if (largo == 2) return ((b[base + 2 * i] & 0xFF) << 8) | (b[base + 2 * i + 1] & 0xFF);
        return b[base + i] & 0xFF;
    }

    static int escalaPbm(long v, long maximo) throws GandrPng.Falha {
        if (v > maximo) throw new GandrPng.Falha("valor " + v + " passa do máximo " + maximo);
        return (int) ((v * 255 + maximo / 2) / maximo);
    }

    static void linhasDe70(List<String> valores, StringBuilder s) {
        StringBuilder linha = new StringBuilder();
        for (String v : valores) {
            if (linha.length() > 0 && linha.length() + 1 + v.length() > 70) {
                s.append(linha).append('\n');
                linha.setLength(0);
            }
            if (linha.length() > 0) linha.append(' ');
            linha.append(v);
        }
        if (linha.length() > 0) s.append(linha).append('\n');
    }

    static String netpbmTexto(Imagem img, String formato) {
        String magico = formato.equals("pbm") ? "P1" : formato.equals("pgm") ? "P2" : "P3";
        String max = formato.equals("pbm") ? "" : "\n255";
        StringBuilder s = new StringBuilder(magico + "\n" + img.l + " " + img.a + max + "\n");
        for (int y = 0; y < img.a; y++) {
            List<String> linha = new ArrayList<>();
            for (int x = 0; x < img.l; x++) {
                int c = img.get(x, y);
                switch (formato) {
                    case "pbm" -> linha.add(luminancia(c) < 128 ? "1" : "0");
                    case "pgm" -> linha.add(String.valueOf(luminancia(c)));
                    default -> {
                        linha.add(String.valueOf(pxR(c)));
                        linha.add(String.valueOf(pxG(c)));
                        linha.add(String.valueOf(pxB(c)));
                    }
                }
            }
            linhasDe70(linha, s);
        }
        return s.toString();
    }

    static byte[] netpbmBinario(Imagem img, String formato) {
        String magico = formato.equals("pbm") ? "P4" : formato.equals("pgm") ? "P5" : "P6";
        String cab = magico + "\n" + img.l + " " + img.a + "\n" + (formato.equals("pbm") ? "" : "255\n");
        java.io.ByteArrayOutputStream b = new java.io.ByteArrayOutputStream();
        b.writeBytes(cab.getBytes(StandardCharsets.UTF_8));
        for (int y = 0; y < img.a; y++) {
            switch (formato) {
                case "pbm" -> {
                    for (int x0 = 0; x0 < img.l; x0 += 8) {
                        int byt = 0;
                        for (int i = 0; i < 8 && x0 + i < img.l; i++) {
                            if (luminancia(img.get(x0 + i, y)) < 128) byt |= 0x80 >> i;
                        }
                        b.write(byt);
                    }
                }
                case "pgm" -> {
                    for (int x = 0; x < img.l; x++) b.write(luminancia(img.get(x, y)));
                }
                default -> {
                    for (int x = 0; x < img.l; x++) {
                        int c = img.get(x, y);
                        b.write(pxR(c));
                        b.write(pxG(c));
                        b.write(pxB(c));
                    }
                }
            }
        }
        return b.toByteArray();
    }

    static Imagem lerBytesImagem(byte[] b) {
        if (b.length >= 8 && Arrays.equals(Arrays.copyOf(b, 8), GandrPng.ASSINATURA)) {
            GandrPng p;
            try {
                p = GandrPng.decodificar(b);
            } catch (GandrPng.Falha e) {
                throw erroImagem("PNG inválido: " + e.getMessage());
            }
            int[] px = new int[p.largura * p.altura];
            for (int i = 0; i < px.length; i++) {
                px[i] = px(p.rgba[4 * i] & 0xFF, p.rgba[4 * i + 1] & 0xFF, p.rgba[4 * i + 2] & 0xFF, p.rgba[4 * i + 3] & 0xFF);
            }
            Imagem img = new Imagem(p.largura, p.altura, px);
            img.formato = "png";
            return img;
        }
        if (b.length == 0 || b[0] != 'P') {
            throw erroImagem("o conteúdo não é uma imagem PNG nem Netpbm (PBM, PGM ou PPM)");
        }
        try {
            return lerNetpbm(b);
        } catch (GandrPng.Falha e) {
            throw erroImagem("Netpbm inválido: " + e.getMessage());
        }
    }

    /** Os bytes de um arquivo (no ambiente isolado, como a máquina do Gandr os guarda em memória). */
    static byte[] lerBytes(String c) {
        if (ISOLADO) {
            String t = MEMORIA.get(c);
            if (t == null) throw naoExiste(c);
            if (!t.isEmpty() && t.codePointAt(0) == MARCA_BINARIO) {
                int[] cps = t.codePoints().skip(1).toArray();
                byte[] r = new byte[cps.length];
                for (int i = 0; i < cps.length; i++) r[i] = (byte) cps[i];
                return r;
            }
            return t.getBytes(StandardCharsets.UTF_8);
        }
        try {
            return java.nio.file.Files.readAllBytes(caminhoDisco(c));
        } catch (java.io.IOException e) {
            throw erroArquivo(c, motivoDisco(e));
        }
    }

    static void gravarBytes(String c, byte[] b) {
        if (ISOLADO) {
            String texto = null;
            try {
                texto = StandardCharsets.UTF_8.newDecoder()
                    .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                    .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT)
                    .decode(java.nio.ByteBuffer.wrap(b)).toString();
            } catch (java.nio.charset.CharacterCodingException e) {
                texto = null;
            }
            if (texto == null || (!texto.isEmpty() && texto.codePointAt(0) == MARCA_BINARIO)) {
                StringBuilder s = new StringBuilder();
                s.appendCodePoint(MARCA_BINARIO);
                for (byte x : b) s.append((char) (x & 0xFF));
                texto = s.toString();
            }
            MEMORIA.put(c, texto);
            return;
        }
        try {
            java.nio.file.Files.write(caminhoDisco(c), b);
        } catch (java.io.IOException e) {
            throw erroArquivo(c, motivoDisco(e));
        }
    }

    static void salvarImagem(Imagem img, String caminho, boolean binario) {
        int p = caminho.lastIndexOf('.');
        String ext = p < 0 ? "" : caminho.substring(p + 1).toLowerCase(Locale.ROOT);
        switch (ext) {
            case "png" -> gravarBytes(caminho, img.png());
            case "ppm", "pgm", "pbm" -> {
                if (binario) {
                    gravarBytes(caminho, netpbmBinario(img, ext));
                } else {
                    gravarArquivo(caminho, netpbmTexto(img, ext), false);
                }
            }
            default -> throw erroImagem("não sei gravar imagens com a extensão \"" + ext + "\"");
        }
    }

    static String textoTerminal(Imagem img, long colunas) {
        int l = (int) Math.min(img.l, Math.max(colunas, 1));
        int a = (int) Math.max(1, arredondarLonge((double) img.a * l / img.l));
        Imagem r;
        try {
            r = img.redimensionar(l, a, false);
        } catch (Erro e) {
            r = img;
        }
        StringBuilder s = new StringBuilder();
        for (int y = 0; y < r.a; y += 2) {
            long anterior = Long.MIN_VALUE;
            for (int x = 0; x < r.l; x++) {
                int cima = comporCor(BRANCO_PX, r.get(x, y));
                int baixo = y + 1 < r.a ? comporCor(BRANCO_PX, r.get(x, y + 1)) : BRANCO_PX;
                long par = ((long) cima << 32) | (baixo & 0xFFFFFFFFL);
                if (par != anterior) {
                    s.append("\u001b[38;2;").append(pxR(cima)).append(';').append(pxG(cima)).append(';').append(pxB(cima))
                        .append("m\u001b[48;2;").append(pxR(baixo)).append(';').append(pxG(baixo)).append(';')
                        .append(pxB(baixo)).append('m');
                    anterior = par;
                }
                s.append('▀');
            }
            s.append("\u001b[0m\n");
        }
        return s.toString();
    }

    static Imagem imgArg(Object v) {
        if (v instanceof Imagem i) return i;
        throw new ErroDeTipo("esperava imagem, mas recebeu " + tipoDe(v));
    }

    static Cor corArgV(Object v) {
        if (v instanceof Cor c) return c;
        throw new ErroDeTipo("esperava cor, mas recebeu " + tipoDe(v));
    }

    static long tamanhoArg(Object[] a, int i, String oQue) {
        long n = inteiroArg(argumento(a, i));
        if (n <= 0) throw erroImagem(oQue + " precisa ser maior que zero (recebeu " + n + ")");
        return n;
    }

    static int[] pixelArg(Imagem img, Object[] a, int i) {
        long x = inteiroArg(argumento(a, i)), y = inteiroArg(argumento(a, i + 1));
        if (!img.dentro(x, y)) {
            throw new ErroDeIndice("o pixel (" + x + ", " + y + ") está fora da imagem de " + img.l + " x " + img.a
                + " (x de 0 a " + (img.l - 1) + ", y de 0 a " + (img.a - 1) + ")");
        }
        return new int[] {(int) x, (int) y};
    }

    static boolean logicoArgImg(Object[] a, int i) {
        return Boolean.TRUE.equals(argumento(a, i));
    }

    static double realArgImg(Object[] a, int i) {
        Object v = argumento(a, i);
        if (v instanceof Long || v instanceof Integer || v instanceof Double) return ((Number) v).doubleValue();
        if (v == null) throw new ErroDeTipo("faltou um argumento real");
        throw new ErroDeTipo("esperava real, mas recebeu " + tipoDe(v));
    }

    static List<?> itensDe(Object v) {
        if (v instanceof Tupla t) return t.itens();
        if (v instanceof List<?> l) return l;
        return null;
    }

    static long[][] pontosPoligono(Object v) {
        List<?> lista = itensDe(v);
        Erro ruim = erroImagem("os pontos do polígono são um vetor de pares (x, y)");
        if (lista == null || lista.size() < 2) throw ruim;
        long[][] r = new long[lista.size()][];
        for (int i = 0; i < r.length; i++) {
            List<?> p = itensDe(lista.get(i));
            if (p == null || p.size() != 2 || !(p.get(0) instanceof Long x) || !(p.get(1) instanceof Long y)) throw ruim;
            r[i] = new long[] {x, y};
        }
        return r;
    }

    static double[][] nucleoDe(Object v) {
        Erro ruim = erroImagem("o núcleo precisa ser uma matriz de números com lados ímpares (3 x 3, 5 x 5...)");
        if (!(v instanceof List<?> linhas)) throw ruim;
        double[][] k = new double[linhas.size()][];
        for (int j = 0; j < k.length; j++) {
            if (!(linhas.get(j) instanceof List<?> l)) throw ruim;
            k[j] = new double[l.size()];
            for (int i = 0; i < l.size(); i++) {
                Object x = l.get(i);
                if (x instanceof Long || x instanceof Integer || x instanceof Double) {
                    k[j][i] = ((Number) x).doubleValue();
                } else {
                    throw ruim;
                }
            }
        }
        int w = k.length == 0 ? 0 : k[0].length;
        if (k.length % 2 == 0 || w % 2 == 0) throw ruim;
        for (double[] l : k) {
            if (l.length != w) throw ruim;
        }
        return k;
    }

    static double[][] nucleoPronto(String nome) {
        double[][] m;
        double f = 1.0;
        switch (normalizarNomeCor(nome)) {
            case "desfoque" -> {
                m = new double[][] {{1, 1, 1}, {1, 1, 1}, {1, 1, 1}};
                f = 1.0 / 9.0;
            }
            case "gaussiano" -> {
                m = new double[][] {{1, 2, 1}, {2, 4, 2}, {1, 2, 1}};
                f = 1.0 / 16.0;
            }
            case "nitidez" -> m = new double[][] {{0, -1, 0}, {-1, 5, -1}, {0, -1, 0}};
            case "bordas" -> m = new double[][] {{-1, -1, -1}, {-1, 8, -1}, {-1, -1, -1}};
            case "sobelx" -> m = new double[][] {{-1, 0, 1}, {-2, 0, 2}, {-1, 0, 1}};
            case "sobely" -> m = new double[][] {{-1, -2, -1}, {0, 0, 0}, {1, 2, 1}};
            case "relevo" -> m = new double[][] {{-2, -1, 0}, {-1, 1, 1}, {0, 1, 2}};
            default -> {
                return null;
            }
        }
        for (double[] l : m) {
            for (int i = 0; i < l.length; i++) l[i] *= f;
        }
        return m;
    }

    static Imagem deMatriz(Object v) {
        if (!(v instanceof List<?> linhas)) throw erroImagem("imagens.deMatriz recebe um vetor de linhas");
        List<Integer> px = new ArrayList<>();
        int l = -1;
        for (int y = 0; y < linhas.size(); y++) {
            if (!(linhas.get(y) instanceof List<?> linha)) throw erroImagem("a linha " + y + " da matriz não é um vetor");
            if (l < 0) l = linha.size();
            if (l != linha.size()) {
                throw erroImagem("a linha " + y + " da matriz tem " + linha.size() + " elementos, mas a primeira tem " + l);
            }
            for (Object x : linha) px.add(corDe(x));
        }
        Imagem img = Imagem.nova(Math.max(l, 0), linhas.size(), PRETO_PX);
        for (int i = 0; i < px.size(); i++) img.px[i] = px.get(i);
        return img;
    }

    public static Object imagens_Imagem(Object... a) {
        long l = tamanhoArg(a, 0, "a largura");
        long h = tamanhoArg(a, 1, "a altura");
        return Imagem.nova(l, h, corArg(a, 2, PRETO_PX));
    }

    public static Object imagens_ler(Object... a) {
        return lerBytesImagem(lerBytes(textoArg(argumento(a, 0))));
    }

    public static Object imagens_deTexto(Object... a) {
        return lerBytesImagem(textoArg(argumento(a, 0)).getBytes(StandardCharsets.UTF_8));
    }

    public static Object imagens_deMatriz(Object... a) {
        return deMatriz(argumento(a, 0));
    }

    public static Object imagens_cor(Object... a) {
        if (argumento(a, 1) == null) return new Cor(corDe(argumento(a, 0)));
        int[] c = new int[4];
        c[3] = 255;
        for (int i = 0; i < 4; i++) {
            if (i == 3 && argumento(a, 3) == null) break;
            long v = inteiroArg(argumento(a, i));
            if (v < 0 || v > 255) throw erroImagem("os canais de uma cor vão de 0 a 255 (recebeu " + v + ")");
            c[i] = (int) v;
        }
        return new Cor(px(c[0], c[1], c[2], c[3]));
    }

    public static List<String> imagens_cores(Object... a) {
        return new ArrayList<>(Arrays.asList(NOMES_CORES));
    }

    public static List<List<Double>> imagens_nucleo(Object... a) {
        String n = textoArg(argumento(a, 0));
        double[][] k = nucleoPronto(n);
        if (k == null) throw erroImagem("não conheço o núcleo \"" + n + "\"");
        List<List<Double>> r = new ArrayList<>();
        for (double[] l : k) {
            List<Double> x = new ArrayList<>();
            for (double v : l) x.add(v);
            r.add(x);
        }
        return r;
    }

    public static Object imagem_largura(Object t, Object... a) {
        return (long) imgArg(t).l;
    }

    public static Object imagem_altura(Object t, Object... a) {
        return (long) imgArg(t).a;
    }

    public static Object imagem_formato(Object t, Object... a) {
        return imgArg(t).formato;
    }

    public static Object imagem_valorMaximo(Object t, Object... a) {
        return (long) imgArg(t).maximo;
    }

    public static Object imagem_obter(Object t, Object... a) {
        Imagem i = imgArg(t);
        int[] p = pixelArg(i, a, 0);
        return new Cor(i.get(p[0], p[1]));
    }

    public static Object imagem_definir(Object t, Object... a) {
        int c = corDe(argumento(a, 2));
        Imagem i = imgArg(t);
        int[] p = pixelArg(i, a, 0);
        i.px[p[1] * i.l + p[0]] = c;
        return null;
    }

    public static Object imagem_pixels(Object t, Object... a) {
        Imagem i = imgArg(t);
        List<Object> r = new ArrayList<>();
        for (int y = 0; y < i.a; y++) {
            List<Object> l = new ArrayList<>();
            for (int x = 0; x < i.l; x++) l.add(new Cor(i.get(x, y)));
            r.add(l);
        }
        return r;
    }

    public static Object imagem_cinzas(Object t, Object... a) {
        Imagem i = imgArg(t);
        List<Object> r = new ArrayList<>();
        for (int y = 0; y < i.a; y++) {
            List<Object> l = new ArrayList<>();
            for (int x = 0; x < i.l; x++) l.add((long) luminancia(i.get(x, y)));
            r.add(l);
        }
        return r;
    }

    public static Object imagem_copiar(Object t, Object... a) {
        return imgArg(t).copia();
    }

    public static Object imagem_tonsDeCinza(Object t, Object... a) {
        return imgArg(t).mapear(c -> {
            int g = luminancia(c);
            return px(g, g, g, pxA(c));
        });
    }

    public static Object imagem_negativo(Object t, Object... a) {
        return imgArg(t).mapear(c -> px(255 - pxR(c), 255 - pxG(c), 255 - pxB(c), pxA(c)));
    }

    public static Object imagem_brilho(Object t, Object... a) {
        long d = inteiroArg(argumento(a, 0));
        Imagem i = imgArg(t);
        return i.mapear(c -> px((int) Math.max(0, Math.min(255, pxR(c) + d)), (int) Math.max(0, Math.min(255, pxG(c) + d)),
            (int) Math.max(0, Math.min(255, pxB(c) + d)), pxA(c)));
    }

    public static Object imagem_contraste(Object t, Object... a) {
        double k = realArgImg(a, 0);
        Imagem i = imgArg(t);
        return i.mapear(c -> px(canal255((pxR(c) - 128.0) * k + 128.0), canal255((pxG(c) - 128.0) * k + 128.0),
            canal255((pxB(c) - 128.0) * k + 128.0), pxA(c)));
    }

    public static Object imagem_limiarizar(Object t, Object... a) {
        long lim = argumento(a, 0) == null ? 128 : inteiroArg(a[0]);
        Imagem i = imgArg(t);
        return i.mapear(c -> luminancia(c) > lim ? BRANCO_PX : PRETO_PX);
    }

    public static Object imagem_espelharHorizontal(Object t, Object... a) {
        Imagem i = imgArg(t);
        int[] p = new int[i.px.length];
        for (int y = 0; y < i.a; y++) {
            for (int x = 0; x < i.l; x++) p[y * i.l + x] = i.get(i.l - 1 - x, y);
        }
        return i.comPixels(i.l, i.a, p);
    }

    public static Object imagem_espelharVertical(Object t, Object... a) {
        Imagem i = imgArg(t);
        int[] p = new int[i.px.length];
        for (int y = 0; y < i.a; y++) {
            for (int x = 0; x < i.l; x++) p[y * i.l + x] = i.get(x, i.a - 1 - y);
        }
        return i.comPixels(i.l, i.a, p);
    }

    public static Object imagem_girar90(Object t, Object... a) {
        long vezes = argumento(a, 0) == null ? 1 : inteiroArg(a[0]);
        Imagem r = imgArg(t).copia();
        for (long k = 0; k < Math.floorMod(vezes, 4L); k++) {
            int[] p = new int[r.px.length];
            int nl = r.a;
            for (int y = 0; y < r.a; y++) {
                for (int x = 0; x < r.l; x++) p[x * nl + (r.a - 1 - y)] = r.get(x, y);
            }
            r = r.comPixels(r.a, r.l, p);
        }
        return r;
    }

    public static Object imagem_recortar(Object t, Object... a) {
        long x = inteiroArg(argumento(a, 0)), y = inteiroArg(argumento(a, 1));
        long l = tamanhoArg(a, 2, "a largura"), h = tamanhoArg(a, 3, "a altura");
        Imagem i = imgArg(t);
        long x0 = Math.max(x, 0), y0 = Math.max(y, 0);
        long x1 = Math.min(Math.max(x + l, 0), i.l), y1 = Math.min(Math.max(y + h, 0), i.a);
        if (x0 >= x1 || y0 >= y1) {
            throw new ErroDeIndice("o recorte começando em (" + x + ", " + y + ") fica fora da imagem de " + i.l + " x " + i.a);
        }
        int nl = (int) (x1 - x0), na = (int) (y1 - y0);
        int[] p = new int[nl * na];
        for (int yy = 0; yy < na; yy++) {
            for (int xx = 0; xx < nl; xx++) p[yy * nl + xx] = i.get((int) x0 + xx, (int) y0 + yy);
        }
        return i.comPixels(nl, na, p);
    }

    public static Object imagem_redimensionar(Object t, Object... a) {
        long l = tamanhoArg(a, 0, "a largura"), h = tamanhoArg(a, 1, "a altura");
        boolean bilinear = false;
        if (argumento(a, 2) != null) {
            String m = normalizarNomeCor(textoArg(a[2]));
            switch (m) {
                case "vizinho", "vizinhomaisproximo" -> bilinear = false;
                case "bilinear" -> bilinear = true;
                default -> throw erroImagem("modo de redimensionar desconhecido: \"" + m + "\"");
            }
        }
        return imgArg(t).redimensionar(l, h, bilinear);
    }

    public static Object imagem_convoluir(Object t, Object... a) {
        double[][] k = nucleoDe(argumento(a, 0));
        return imgArg(t).convoluir(k);
    }

    public static Object imagem_desfocar(Object t, Object... a) {
        return imgArg(t).convoluir(nucleoPronto("gaussiano"));
    }

    public static Object imagem_nitidez(Object t, Object... a) {
        return imgArg(t).convoluir(nucleoPronto("nitidez"));
    }

    public static Object imagem_bordas(Object t, Object... a) {
        return imgArg(t).sobel();
    }

    public static Object imagem_histograma(Object t, Object... a) {
        int canal = 3;
        if (argumento(a, 0) != null) {
            String c = normalizarNomeCor(textoArg(a[0]));
            canal = switch (c) {
                case "cinza" -> 3;
                case "vermelho", "r" -> 0;
                case "verde", "g" -> 1;
                case "azul", "b" -> 2;
                default -> throw erroImagem("canal desconhecido: \"" + c + "\"");
            };
        }
        Imagem i = imgArg(t);
        long[] h = new long[256];
        for (int c : i.px) h[canal == 3 ? luminancia(c) : (c >>> (24 - 8 * canal)) & 255]++;
        List<Long> r = new ArrayList<>();
        for (long n : h) r.add(n);
        return r;
    }

    public static Object imagem_linha(Object t, Object... a) {
        long[] p = new long[4];
        for (int k = 0; k < 4; k++) p[k] = inteiroArg(argumento(a, k));
        int c = corDe(argumento(a, 4));
        long esp = argumento(a, 5) == null ? 1 : inteiroArg(a[5]);
        Imagem i = imgArg(t);
        if (esp > 1) {
            i.linhaGrossa(p[0] + 0.5, p[1] + 0.5, p[2] + 0.5, p[3] + 0.5, esp, c);
        } else {
            i.linha(p[0], p[1], p[2], p[3], c);
        }
        return null;
    }

    public static Object imagem_poligono(Object t, Object... a) {
        long[][] pts = pontosPoligono(argumento(a, 0));
        int c = corDe(argumento(a, 1));
        boolean cheio = logicoArgImg(a, 2);
        Imagem i = imgArg(t);
        Imagem m = Imagem.nova(i.l, i.a, 0);
        int marca = BRANCO_PX;
        if (cheio) {
            double[][] centros = new double[pts.length][];
            for (int k = 0; k < pts.length; k++) centros[k] = new double[] {pts[k][0] + 0.5, pts[k][1] + 0.5};
            m.poligono(centros, marca);
        }
        for (int k = 0; k < pts.length; k++) {
            long[] p = pts[k], q = pts[(k + 1) % pts.length];
            m.linha(p[0], p[1], q[0], q[1], marca);
        }
        for (int k = 0; k < i.px.length; k++) {
            if (pxA(m.px[k]) > 0) i.px[k] = comporCor(i.px[k], c);
        }
        return null;
    }

    public static Object imagem_retangulo(Object t, Object... a) {
        long x = inteiroArg(argumento(a, 0)), y = inteiroArg(argumento(a, 1));
        long l = inteiroArg(argumento(a, 2)), h = inteiroArg(argumento(a, 3));
        int c = corDe(argumento(a, 4));
        boolean cheio = logicoArgImg(a, 5);
        Imagem i = imgArg(t);
        if (l > 0 && h > 0) {
            if (cheio) {
                for (long yy = y; yy < y + h; yy++) {
                    for (long xx = x; xx < x + l; xx++) i.pintar(xx, yy, c);
                }
            } else {
                long x1 = x + l - 1, y1 = y + h - 1;
                i.linha(x, y, x1, y, c);
                i.linha(x, y1, x1, y1, c);
                i.linha(x, y, x, y1, c);
                i.linha(x1, y, x1, y1, c);
            }
        }
        return null;
    }

    public static Object imagem_circulo(Object t, Object... a) {
        long cx = inteiroArg(argumento(a, 0)), cy = inteiroArg(argumento(a, 1)), r = inteiroArg(argumento(a, 2));
        int c = corDe(argumento(a, 3));
        imgArg(t).circulo(cx, cy, r, c, logicoArgImg(a, 4));
        return null;
    }

    public static Object imagem_preencher(Object t, Object... a) {
        long x = inteiroArg(argumento(a, 0)), y = inteiroArg(argumento(a, 1));
        int c = corDe(argumento(a, 2));
        imgArg(t).balde(x, y, c);
        return null;
    }

    public static Object imagem_salvar(Object t, Object... a) {
        String caminho = textoArg(argumento(a, 0));
        salvarImagem(imgArg(t), caminho, logicoArgImg(a, 1));
        return null;
    }

    public static Object imagem_paraTexto(Object t, Object... a) {
        String f = argumento(a, 0) == null ? "ppm" : textoArg(a[0]).toLowerCase(Locale.ROOT);
        if (!f.equals("ppm") && !f.equals("pgm") && !f.equals("pbm")) {
            throw erroImagem("formato Netpbm desconhecido: \"" + f + "\"");
        }
        return netpbmTexto(imgArg(t), f);
    }

    public static Object imagem_paraSvg(Object t, Object... a) {
        return imgArg(t).svg();
    }

    public static Object imagem_mostrar(Object t, Object... a) {
        long colunas = Math.max(1, argumento(a, 0) == null ? 64 : inteiroArg(a[0]));
        String s = textoTerminal(imgArg(t), colunas);
        if (!s.isEmpty()) {
            System.out.print(s);
            System.out.flush();
        }
        return null;
    }

    static double fatorCor(Object[] a, int i, double padrao) {
        return argumento(a, i) == null ? padrao : realArgImg(a, i);
    }

    public static Object cor_vermelho(Object t, Object... a) {
        return (long) pxR(corArgV(t).c);
    }

    public static Object cor_verde(Object t, Object... a) {
        return (long) pxG(corArgV(t).c);
    }

    public static Object cor_azul(Object t, Object... a) {
        return (long) pxB(corArgV(t).c);
    }

    public static Object cor_alfa(Object t, Object... a) {
        return (long) pxA(corArgV(t).c);
    }

    public static Object cor_cinza(Object t, Object... a) {
        return (long) luminancia(corArgV(t).c);
    }

    public static Object cor_paraHex(Object t, Object... a) {
        int c = corArgV(t).c;
        String s = hexDe(c);
        return pxA(c) != 255 ? s + String.format("%02x", pxA(c)) : s;
    }

    public static Object cor_paraTupla(Object t, Object... a) {
        int c = corArgV(t).c;
        return tupla((long) pxR(c), (long) pxG(c), (long) pxB(c), (long) pxA(c));
    }

    public static Object cor_nome(Object t, Object... a) {
        int c = corArgV(t).c;
        for (int i = 0; i < NOMES_CORES.length; i++) {
            if (VALORES_CORES[i] == c) return NOMES_CORES[i];
        }
        return null;
    }

    public static Object cor_misturar(Object t, Object... a) {
        int outra = corDe(argumento(a, 0));
        double k = fatorCor(a, 1, 0.5);
        return new Cor(misturarCor(corArgV(t).c, outra, k));
    }

    public static Object cor_clarear(Object t, Object... a) {
        double k = fatorCor(a, 0, 0.2);
        int c = corArgV(t).c;
        return new Cor(misturarCor(c, px(255, 255, 255, pxA(c)), k));
    }

    public static Object cor_escurecer(Object t, Object... a) {
        double k = fatorCor(a, 0, 0.2);
        int c = corArgV(t).c;
        return new Cor(misturarCor(c, px(0, 0, 0, pxA(c)), k));
    }

    // ----- gráfico -------------------------------------------------------------------

    /** Uma forma do desenho: 0 linha, 1 polígono, 2 elipse, 3 texto. */
    static final class FormaG {
        int tipo;
        double[][] pts;
        Integer traco;
        Integer fundo;
        int cor;
        double esp;
        double cx;
        double cy;
        double rx;
        double ry;
        String t;
        double tam;
        String ancora;
        boolean vertical;
        boolean negrito;

        static FormaG linha(double[][] pts, int cor, double esp) {
            FormaG f = new FormaG();
            f.tipo = 0;
            f.pts = pts;
            f.cor = cor;
            f.esp = esp;
            return f;
        }

        static FormaG poligono(double[][] pts, Integer traco, double esp, Integer fundo) {
            FormaG f = new FormaG();
            f.tipo = 1;
            f.pts = pts;
            f.traco = traco;
            f.esp = esp;
            f.fundo = fundo;
            return f;
        }

        static FormaG elipse(double cx, double cy, double rx, double ry, Integer traco, double esp, Integer fundo) {
            FormaG f = new FormaG();
            f.tipo = 2;
            f.cx = cx;
            f.cy = cy;
            f.rx = rx;
            f.ry = ry;
            f.traco = traco;
            f.esp = esp;
            f.fundo = fundo;
            return f;
        }

        static FormaG texto(double x, double y, String t, int cor, double tam, String ancora, boolean vertical,
            boolean negrito) {
            FormaG f = new FormaG();
            f.tipo = 3;
            f.cx = x;
            f.cy = y;
            f.t = t;
            f.cor = cor;
            f.tam = tam;
            f.ancora = ancora;
            f.vertical = vertical;
            f.negrito = negrito;
            return f;
        }
    }

    /** Tira o ruído de ponto flutuante das contas com seno e cosseno (e o -0.0). */
    static double limparRuido(double v) {
        double r = arredondarLonge(v * 1e9) / 1e9;
        return r == 0.0 ? 0.0 : r;
    }

    static Erro erroGrafico(String m) {
        return new Erro(m);
    }

    /** O número com `casas` casas, arredondado como o Rust (valor binário exato, empate para o par). */
    static String fixo(double v, int casas) {
        return new java.math.BigDecimal(v).setScale(casas, java.math.RoundingMode.HALF_EVEN).toPlainString();
    }

    static String numG(double x) {
        double r = arredondarLonge(x * 100.0) / 100.0;
        String s = fixo(r, 2);
        if (s.startsWith("-") && r == 0.0) s = s.substring(1);
        while (s.endsWith("0")) s = s.substring(0, s.length() - 1);
        if (s.endsWith(".")) s = s.substring(0, s.length() - 1);
        return s.equals("-0") ? "0" : s;
    }

    static String escaparXml(String t) {
        return t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace("\"", "&quot;");
    }

    static String pintura(String nome, Integer c) {
        if (c == null) return " " + nome + "=\"none\"";
        if (pxA(c) == 255) return " " + nome + "=\"" + hexDe(c) + "\"";
        return " " + nome + "=\"" + hexDe(c) + "\" " + nome + "-opacity=\"" + numG(pxA(c) / 255.0) + "\"";
    }

    static String pontosSvg(double[][] pts) {
        StringBuilder s = new StringBuilder();
        for (double[] p : pts) {
            if (s.length() > 0) s.append(' ');
            s.append(numG(p[0])).append(',').append(numG(p[1]));
        }
        return s.toString();
    }

    static double[][] elipsePts(double cx, double cy, double rx, double ry) {
        int n = (int) Math.max(24, Math.min(180, Math.max(0.0, Math.floor(Math.max(rx, ry) * 0.8))));
        double[][] r = new double[n][];
        for (int i = 0; i < n; i++) {
            double t = (double) i / n * 2.0 * Math.PI;
            r[i] = new double[] {cx + rx * StrictMath.cos(t), cy + ry * StrictMath.sin(t)};
        }
        return r;
    }

    static int contarChars(String t) {
        return t.codePointCount(0, t.length());
    }

    static String espacos(int n) {
        return n <= 0 ? "" : " ".repeat(n);
    }

    static double remEuclid360(double v) {
        double r = v % 360.0;
        return r < 0 ? r + 360.0 : r;
    }

    /** A lista de formas, em pixels, com y crescendo para baixo. */
    static final class DesenhoG {
        double l;
        double a;
        Integer fundo;
        List<FormaG> formas = new ArrayList<>();

        DesenhoG(double l, double a, Integer fundo) {
            this.l = l;
            this.a = a;
            this.fundo = fundo;
        }

        DesenhoG copia() {
            DesenhoG d = new DesenhoG(l, a, fundo);
            d.formas = new ArrayList<>(formas);
            return d;
        }

        void texto(double x, double y, String t, double tam, String ancora) {
            formas.add(FormaG.texto(x, y, t, px(51, 51, 51, 255), tam, ancora, false, false));
        }

        String svg() {
            String sl = numG(l), sa = numG(a);
            StringBuilder s = new StringBuilder("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"" + sl + "\" height=\""
                + sa + "\" viewBox=\"0 0 " + sl + " " + sa + "\" font-family=\"sans-serif\">");
            if (fundo != null) {
                s.append("<rect width=\"").append(sl).append("\" height=\"").append(sa).append('"')
                    .append(pintura("fill", fundo)).append("/>");
            }
            for (FormaG f : formas) {
                switch (f.tipo) {
                    case 0 -> s.append("<polyline points=\"").append(pontosSvg(f.pts)).append("\" fill=\"none\"")
                        .append(pintura("stroke", f.cor)).append(" stroke-width=\"").append(numG(f.esp))
                        .append("\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>");
                    case 1 -> s.append("<polygon points=\"").append(pontosSvg(f.pts)).append('"')
                        .append(pintura("fill", f.fundo)).append(pintura("stroke", f.traco))
                        .append(f.traco != null ? " stroke-width=\"" + numG(f.esp) + "\" stroke-linejoin=\"round\"" : "")
                        .append("/>");
                    case 2 -> s.append("<ellipse cx=\"").append(numG(f.cx)).append("\" cy=\"").append(numG(f.cy))
                        .append("\" rx=\"").append(numG(f.rx)).append("\" ry=\"").append(numG(f.ry)).append('"')
                        .append(pintura("fill", f.fundo)).append(pintura("stroke", f.traco))
                        .append(f.traco != null ? " stroke-width=\"" + numG(f.esp) + "\"" : "").append("/>");
                    default -> {
                        String giro = f.vertical
                            ? " transform=\"rotate(-90 " + numG(f.cx) + " " + numG(f.cy) + ")\""
                            : "";
                        s.append("<text x=\"").append(numG(f.cx)).append("\" y=\"").append(numG(f.cy))
                            .append("\" font-size=\"").append(numG(f.tam)).append("\" text-anchor=\"").append(f.ancora)
                            .append('"').append(pintura("fill", f.cor)).append(f.negrito ? " font-weight=\"bold\"" : "")
                            .append(giro).append('>').append(escaparXml(f.t)).append("</text>");
                    }
                }
            }
            s.append("</svg>");
            return s.toString();
        }

        private static void contorno(Imagem img, double[][] pts, boolean fechar, int cor, double esp) {
            int n = pts.length;
            int fim = fechar ? n : Math.max(n - 1, 0);
            for (int i = 0; i < fim; i++) {
                double[] p = pts[i], q = pts[(i + 1) % n];
                img.linhaGrossa(p[0], p[1], q[0], q[1], esp, cor);
            }
            if (esp > 2.0) {
                for (double[] p : pts) img.disco(p[0], p[1], esp / 2.0, cor);
            }
        }

        /** A imagem do desenho (os textos ficam de fora). */
        Imagem imagem() {
            long il = (long) Math.max(1.0, arredondarLonge(l)), ia = (long) Math.max(1.0, arredondarLonge(a));
            Imagem img = Imagem.nova(il, ia, fundo != null ? fundo : px(255, 255, 255, 0));
            img.formato = "png";
            for (FormaG f : formas) {
                switch (f.tipo) {
                    case 0 -> contorno(img, f.pts, false, f.cor, f.esp);
                    case 1 -> {
                        if (f.fundo != null) img.poligono(f.pts, f.fundo);
                        if (f.traco != null) contorno(img, f.pts, true, f.traco, f.esp);
                    }
                    case 2 -> {
                        double[][] pts = elipsePts(f.cx, f.cy, f.rx, f.ry);
                        if (f.fundo != null) img.poligono(pts, f.fundo);
                        if (f.traco != null) contorno(img, pts, true, f.traco, f.esp);
                    }
                    default -> {
                    }
                }
            }
            return img;
        }

        /** Os limites de todas as formas (para recortar o desenho da tartaruga), ou null. */
        double[] limites() {
            List<double[]> pts = new ArrayList<>();
            for (FormaG f : formas) {
                switch (f.tipo) {
                    case 0, 1 -> pts.addAll(Arrays.asList(f.pts));
                    case 2 -> {
                        pts.add(new double[] {f.cx - f.rx, f.cy - f.ry});
                        pts.add(new double[] {f.cx + f.rx, f.cy + f.ry});
                    }
                    default -> {
                        pts.add(new double[] {f.cx, f.cy});
                        pts.add(new double[] {f.cx + contarChars(f.t) * f.tam * 0.6, f.cy - f.tam});
                    }
                }
            }
            if (pts.isEmpty()) return null;
            double[] r = {pts.get(0)[0], pts.get(0)[1], pts.get(0)[0], pts.get(0)[1]};
            for (double[] p : pts) {
                r[0] = Math.min(r[0], p[0]);
                r[1] = Math.min(r[1], p[1]);
                r[2] = Math.max(r[2], p[0]);
                r[3] = Math.max(r[3], p[1]);
            }
            return r;
        }

        /** O desenho em pontos braille, até `colunas` caracteres de largura. */
        String braille(int colunas, boolean recortar) {
            double ox, oy, tl, ta;
            if (recortar) {
                double[] lim = limites();
                if (lim == null) return "";
                double m = 2.0;
                ox = lim[0] - m;
                oy = lim[1] - m;
                tl = (lim[2] - lim[0]) + 2.0 * m;
                ta = (lim[3] - lim[1]) + 2.0 * m;
            } else {
                ox = 0;
                oy = 0;
                tl = l;
                ta = a;
            }
            double pontosX = colunas * 2;
            double escala = Math.min(Math.min(pontosX / Math.max(tl, 1.0), 1.0), 160.0 / Math.max(ta, 1.0));
            int w = Math.max((int) Math.max(0.0, Math.ceil(tl * escala)), 2);
            int h = Math.max((int) Math.max(0.0, Math.ceil(ta * escala)), 4);
            BrailleG b = new BrailleG(w, h);
            List<Object[]> textos = new ArrayList<>();
            for (FormaG f : formas) {
                switch (f.tipo) {
                    case 0 -> b.caminho(mapa(f.pts, ox, oy, escala), false);
                    case 1 -> {
                        double[][] q = mapa(f.pts, ox, oy, escala);
                        if (f.fundo != null) b.encher(q);
                        b.caminho(q, true);
                    }
                    case 2 -> {
                        double[][] q = mapa(elipsePts(f.cx, f.cy, f.rx, f.ry), ox, oy, escala);
                        if (f.fundo != null) b.encher(q);
                        b.caminho(q, true);
                    }
                    default -> {
                        double x = (f.cx - ox) * escala, y = (f.cy - oy) * escala;
                        textos.add(new Object[] {(int) Math.max(0.0, x / 2.0), (int) Math.max(0.0, y / 4.0), f.t});
                    }
                }
            }
            List<int[]> linhas = new ArrayList<>();
            for (String s : b.linhas()) linhas.add(s.codePoints().toArray());
            int ultima = Math.max((h + 3) / 4 - 1, 0);
            for (Object[] t : textos) {
                int cx = (Integer) t[0], cy = Math.min((Integer) t[1], ultima);
                if (cy < linhas.size()) {
                    int[] l = linhas.get(cy);
                    int[] cps = ((String) t[2]).codePoints().toArray();
                    for (int i = 0; i < cps.length; i++) {
                        if (cx + i < l.length) l[cx + i] = cps[i];
                    }
                }
            }
            StringBuilder s = new StringBuilder();
            for (int i = 0; i < linhas.size(); i++) {
                if (i > 0) s.append('\n');
                int[] l = linhas.get(i);
                s.append(semEspacoNoFim(new String(l, 0, l.length)));
            }
            return s.toString();
        }

        private static double[][] mapa(double[][] pts, double ox, double oy, double escala) {
            double[][] r = new double[pts.length][];
            for (int i = 0; i < pts.length; i++) r[i] = new double[] {(pts[i][0] - ox) * escala, (pts[i][1] - oy) * escala};
            return r;
        }
    }

    /** Como o trim_end do Rust: tira o espaço em branco Unicode do fim. */
    static String semEspacoNoFim(String s) {
        int fim = s.length();
        while (fim > 0) {
            int c = s.codePointBefore(fim);
            if (!Character.isWhitespace(c) && !Character.isSpaceChar(c)) break;
            fim -= Character.charCount(c);
        }
        return s.substring(0, fim);
    }

    static final class BrailleG {
        final int w;
        final int h;
        final boolean[] pontos;

        BrailleG(int w, int h) {
            this.w = w;
            this.h = h;
            pontos = new boolean[w * h];
        }

        void marcar(double x, double y) {
            if (x >= 0.0 && y >= 0.0) {
                long xi = (long) x, yi = (long) y;
                if (xi < w && yi < h) pontos[(int) yi * w + (int) xi] = true;
            }
        }

        void linha(double[] p, double[] q) {
            int n = (int) Math.max(1.0, Math.ceil(Math.max(Math.abs(q[0] - p[0]), Math.abs(q[1] - p[1]))));
            for (int i = 0; i <= n; i++) {
                double t = (double) i / n;
                marcar(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t);
            }
        }

        void caminho(double[][] pts, boolean fechar) {
            for (int i = 0; i + 1 < pts.length; i++) linha(pts[i], pts[i + 1]);
            if (fechar && pts.length > 2) linha(pts[pts.length - 1], pts[0]);
            if (pts.length == 1) marcar(pts[0][0], pts[0][1]);
        }

        void encher(double[][] pts) {
            if (pts.length < 3) return;
            for (int y = 0; y < h; y++) {
                double yc = y + 0.5;
                List<Double> xs = new ArrayList<>();
                for (int i = 0; i < pts.length; i++) {
                    double[] a = pts[i], b = pts[(i + 1) % pts.length];
                    if ((a[1] <= yc) != (b[1] <= yc)) xs.add(a[0] + (yc - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
                xs.sort(Double::compare);
                for (int k = 0; k + 1 < xs.size(); k += 2) {
                    double x = Math.max(arredondarLonge(xs.get(k)), 0.0);
                    while (x < xs.get(k + 1)) {
                        marcar(x, y);
                        x += 1.0;
                    }
                }
            }
        }

        List<String> linhas() {
            int[][] bits = {{0x01, 0x08}, {0x02, 0x10}, {0x04, 0x20}, {0x40, 0x80}};
            List<String> r = new ArrayList<>();
            for (int cy = 0; cy < (h + 3) / 4; cy++) {
                StringBuilder s = new StringBuilder();
                for (int cx = 0; cx < (w + 1) / 2; cx++) {
                    int v = 0;
                    for (int dy = 0; dy < 4; dy++) {
                        for (int dx = 0; dx < 2; dx++) {
                            int x = cx * 2 + dx, y = cy * 4 + dy;
                            if (x < w && y < h && pontos[y * w + x]) v |= bits[dy][dx];
                        }
                    }
                    s.append(v == 0 ? ' ' : (char) (0x2800 + v));
                }
                r.add(s.toString());
            }
            return r;
        }
    }

    // saídas comuns

    static void salvarDesenho(String caminho, DesenhoG d) {
        int p = caminho.lastIndexOf('.');
        String ext = p < 0 ? "" : caminho.substring(p + 1).toLowerCase(Locale.ROOT);
        switch (ext) {
            case "svg" -> gravarArquivo(caminho, d.svg(), false);
            case "png" -> gravarBytes(caminho, d.imagem().png());
            default -> throw erroGrafico("não sei gravar desenhos com a extensão \"" + ext + "\"");
        }
    }

    static void mostrarTexto(String t) {
        if (!t.isEmpty()) {
            System.out.print(t + "\n");
            System.out.flush();
        }
    }

    static double espessuraArg(Object[] a, int i, double padrao) {
        return Math.max(argumento(a, i) == null ? padrao : realArgImg(a, i), 0.1);
    }

    static Integer corOpcional(Object[] a, int i) {
        Object v = argumento(a, i);
        return v == null ? null : corDe(v);
    }

    static double tamanhoGrafico(Object[] a, int i, double padrao, String oQue) {
        long v = argumento(a, i) == null ? (long) padrao : inteiroArg(a[i]);
        if (v < 1 || v > 4000) throw erroGrafico(oQue + " precisa ficar entre 1 e 4000 (recebeu " + v + ")");
        return v;
    }

    static double realOuPadrao(Object[] a, int i, double padrao) {
        return argumento(a, i) == null ? padrao : realArgImg(a, i);
    }

    // tartaruga

    static final class Tartaruga implements Nativo {
        double x;
        double y;
        double ang;
        boolean caneta = true;
        int cor = PRETO_PX;
        double esp = 1.0;
        DesenhoG des;
        Integer preCor;
        List<double[]> prePts;
        int prePos;

        Tartaruga(double l, double a) {
            des = new DesenhoG(l, a, px(255, 255, 255, 255));
        }

        public String tipoGandr() {
            return "tartaruga";
        }

        @Override
        public String toString() {
            return "<tartaruga em (" + numG(x) + ", " + numG(y) + ") virada para " + numG(ang) + " graus>";
        }

        double[] tela(double px, double py) {
            return new double[] {des.l / 2.0 + px, des.a / 2.0 - py};
        }

        void ir(double nx, double ny) {
            double[] p = tela(x, y), q = tela(nx, ny);
            if (caneta) {
                boolean junta = false;
                if (!des.formas.isEmpty()) {
                    FormaG u = des.formas.get(des.formas.size() - 1);
                    if (u.tipo == 0 && u.cor == cor && u.esp == esp) {
                        double[] ult = u.pts[u.pts.length - 1];
                        if (ult[0] == p[0] && ult[1] == p[1]) {
                            double[][] n = Arrays.copyOf(u.pts, u.pts.length + 1);
                            n[u.pts.length] = q;
                            u.pts = n;
                            junta = true;
                        }
                    }
                }
                if (!junta) des.formas.add(FormaG.linha(new double[][] {p, q}, cor, esp));
            }
            if (prePts != null) prePts.add(q);
            x = nx;
            y = ny;
        }

        void frente(double d) {
            double r = Math.toRadians(ang);
            double nx = x + d * StrictMath.cos(r), ny = y + d * StrictMath.sin(r);
            ir(limpar(nx), limpar(ny));
        }

        private static double limpar(double v) {
            double r = arredondarLonge(v);
            return Math.abs(v - r) < 1e-9 ? r : v;
        }

        void circulo(double raio, double extensao) {
            if (raio == 0.0) return;
            double normal = Math.toRadians(ang + 90.0);
            double ccx = x + raio * StrictMath.cos(normal), ccy = y + raio * StrictMath.sin(normal);
            double total = Math.signum(raio) * extensao;
            int passos = Math.max((int) Math.max(0.0, Math.ceil(Math.abs(extensao) / 5.0)), 4);
            double inicio = ang;
            for (int i = 1; i <= passos; i++) {
                double g = inicio + total * i / (double) passos;
                double r = Math.toRadians(g - 90.0);
                ang = g;
                ir(ccx + raio * StrictMath.cos(r), ccy + raio * StrictMath.sin(r));
            }
            ang = remEuclid360(inicio + total);
        }

        void comecarPreenchimento(int c) {
            preCor = c;
            prePts = new ArrayList<>();
            prePts.add(tela(x, y));
            prePos = des.formas.size();
        }

        void terminarPreenchimento() {
            if (prePts != null) {
                if (prePts.size() >= 3) {
                    des.formas.add(prePos, FormaG.poligono(prePts.toArray(new double[0][]), null, 0.0, preCor));
                }
                prePts = null;
                preCor = null;
            }
        }
    }

    static Tartaruga tartArg(Object v) {
        if (v instanceof Tartaruga t) return t;
        throw new ErroDeTipo("esperava tartaruga, mas recebeu " + tipoDe(v));
    }

    public static Object grafico_Tartaruga(Object... a) {
        double l = tamanhoGrafico(a, 0, 400, "a largura");
        double h = tamanhoGrafico(a, 1, 400, "a altura");
        return new Tartaruga(l, h);
    }

    public static Object tartaruga_frente(Object t, Object... a) {
        double d = realArgImg(a, 0);
        tartArg(t).frente(d);
        return null;
    }

    public static Object tartaruga_tras(Object t, Object... a) {
        double d = realArgImg(a, 0);
        tartArg(t).frente(-d);
        return null;
    }

    public static Object tartaruga_esquerda(Object t, Object... a) {
        double g = realArgImg(a, 0);
        Tartaruga x = tartArg(t);
        x.ang = remEuclid360(x.ang + g);
        return null;
    }

    public static Object tartaruga_direita(Object t, Object... a) {
        double g = realArgImg(a, 0);
        Tartaruga x = tartArg(t);
        x.ang = remEuclid360(x.ang - g);
        return null;
    }

    public static Object tartaruga_levantar(Object t, Object... a) {
        tartArg(t).caneta = false;
        return null;
    }

    public static Object tartaruga_abaixar(Object t, Object... a) {
        tartArg(t).caneta = true;
        return null;
    }

    public static Object tartaruga_cor(Object t, Object... a) {
        int c = corDe(argumento(a, 0));
        tartArg(t).cor = c;
        return null;
    }

    public static Object tartaruga_espessura(Object t, Object... a) {
        double e = espessuraArg(a, 0, 1.0);
        tartArg(t).esp = e;
        return null;
    }

    public static Object tartaruga_irPara(Object t, Object... a) {
        double x = realArgImg(a, 0), y = realArgImg(a, 1);
        tartArg(t).ir(x, y);
        return null;
    }

    public static Object tartaruga_apontar(Object t, Object... a) {
        double g = realArgImg(a, 0);
        tartArg(t).ang = remEuclid360(g);
        return null;
    }

    public static Object tartaruga_casa(Object t, Object... a) {
        Tartaruga x = tartArg(t);
        x.ir(0.0, 0.0);
        x.ang = 0.0;
        return null;
    }

    public static Object tartaruga_circulo(Object t, Object... a) {
        double r = realArgImg(a, 0);
        double ext = realOuPadrao(a, 1, 360.0);
        tartArg(t).circulo(r, ext);
        return null;
    }

    public static Object tartaruga_comecarPreenchimento(Object t, Object... a) {
        Integer c = corOpcional(a, 0);
        Tartaruga x = tartArg(t);
        x.comecarPreenchimento(c != null ? c : x.cor);
        return null;
    }

    public static Object tartaruga_terminarPreenchimento(Object t, Object... a) {
        tartArg(t).terminarPreenchimento();
        return null;
    }

    public static Object tartaruga_preencher(Object t, Object... a) {
        int c = corDe(argumento(a, 0));
        Object f = argumento(a, 1);
        tartArg(t).comecarPreenchimento(c);
        chamarValor(f);
        tartArg(t).terminarPreenchimento();
        return null;
    }

    public static Object tartaruga_escrever(Object t, Object... a) {
        String s = textoArg(argumento(a, 0));
        double tam = realOuPadrao(a, 1, 14.0);
        Tartaruga x = tartArg(t);
        double[] p = x.tela(x.x, x.y);
        x.des.formas.add(FormaG.texto(p[0], p[1], s, x.cor, tam, "start", false, false));
        return null;
    }

    public static Object tartaruga_ponto(Object t, Object... a) {
        Double d = argumento(a, 0) == null ? null : realArgImg(a, 0);
        Integer c = corOpcional(a, 1);
        Tartaruga x = tartArg(t);
        double dd = d != null ? d : Math.max(x.esp + 4.0, x.esp * 2.0);
        double[] p = x.tela(x.x, x.y);
        x.des.formas.add(FormaG.elipse(p[0], p[1], dd / 2.0, dd / 2.0, null, 0.0, c != null ? c : x.cor));
        return null;
    }

    public static Object tartaruga_posicao(Object t, Object... a) {
        Tartaruga x = tartArg(t);
        return tupla(limparRuido(x.x), limparRuido(x.y));
    }

    public static Object tartaruga_direcao(Object t, Object... a) {
        return limparRuido(tartArg(t).ang);
    }

    public static Object tartaruga_velocidade(Object t, Object... a) {
        tartArg(t);
        return null;
    }

    public static Object tartaruga_fundo(Object t, Object... a) {
        int c = corDe(argumento(a, 0));
        tartArg(t).des.fundo = c;
        return null;
    }

    public static Object tartaruga_limpar(Object t, Object... a) {
        Tartaruga x = tartArg(t);
        x.des.formas.clear();
        x.prePts = null;
        x.preCor = null;
        return null;
    }

    public static Object tartaruga_paraSvg(Object t, Object... a) {
        return tartArg(t).des.svg();
    }

    public static Object tartaruga_paraTexto(Object t, Object... a) {
        return tartArg(t).des.braille(60, true);
    }

    public static Object tartaruga_paraImagem(Object t, Object... a) {
        return tartArg(t).des.imagem();
    }

    public static Object tartaruga_salvar(Object t, Object... a) {
        String c = textoArg(argumento(a, 0));
        salvarDesenho(c, tartArg(t).des.copia());
        return null;
    }

    public static Object tartaruga_mostrar(Object t, Object... a) {
        mostrarTexto(tartArg(t).des.braille(60, true));
        return null;
    }

    // tela

    static final class Tela implements Nativo {
        final DesenhoG d;

        Tela(DesenhoG d) {
            this.d = d;
        }

        public String tipoGandr() {
            return "tela";
        }

        @Override
        public String toString() {
            int n = d.formas.size();
            return "<tela " + numG(d.l) + "x" + numG(d.a) + " com " + n + " forma" + (n == 1 ? "" : "s") + ">";
        }
    }

    static DesenhoG telaArg(Object v) {
        if (v instanceof Tela t) return t.d;
        throw new ErroDeTipo("esperava tela, mas recebeu " + tipoDe(v));
    }

    static Object porForma(Object t, FormaG f) {
        telaArg(t).formas.add(f);
        return null;
    }

    static double[][] pontosGrafico(Object v) {
        Erro ruim = erroGrafico("os pontos do polígono são um vetor de pares (x, y)");
        List<Object> lista = v == null ? null : valoresDe(v);
        if (lista == null) throw ruim;
        double[][] r = new double[lista.size()][];
        for (int i = 0; i < r.length; i++) {
            List<Object> par = lista.get(i) == null ? null : valoresDe(lista.get(i));
            if (par == null || par.size() != 2) throw ruim;
            r[i] = new double[] {comoRealG(par.get(0), ruim), comoRealG(par.get(1), ruim)};
        }
        return r;
    }

    static double comoRealG(Object v, Erro ruim) {
        if (v instanceof Long || v instanceof Integer || v instanceof Double) return ((Number) v).doubleValue();
        throw ruim;
    }

    public static Object grafico_Tela(Object... a) {
        double l = tamanhoGrafico(a, 0, 400, "a largura");
        double h = tamanhoGrafico(a, 1, 300, "a altura");
        int fundo = corArg(a, 2, px(255, 255, 255, 255));
        return new Tela(new DesenhoG(l, h, fundo));
    }

    public static Object tela_linha(Object t, Object... a) {
        double[] p = {realArgImg(a, 0), realArgImg(a, 1)};
        double[] q = {realArgImg(a, 2), realArgImg(a, 3)};
        int cor = corArg(a, 4, PRETO_PX);
        double esp = espessuraArg(a, 5, 1.0);
        return porForma(t, FormaG.linha(new double[][] {p, q}, cor, esp));
    }

    public static Object tela_retangulo(Object t, Object... a) {
        double x = realArgImg(a, 0), y = realArgImg(a, 1), l = realArgImg(a, 2), h = realArgImg(a, 3);
        int traco = corArg(a, 4, PRETO_PX);
        Integer fundo = corOpcional(a, 5);
        return porForma(t, FormaG.poligono(new double[][] {{x, y}, {x + l, y}, {x + l, y + h}, {x, y + h}}, traco, 1.0,
            fundo));
    }

    public static Object tela_circulo(Object t, Object... a) {
        double cx = realArgImg(a, 0), cy = realArgImg(a, 1), r = realArgImg(a, 2);
        int traco = corArg(a, 3, PRETO_PX);
        Integer fundo = corOpcional(a, 4);
        return porForma(t, FormaG.elipse(cx, cy, Math.abs(r), Math.abs(r), traco, 1.0, fundo));
    }

    public static Object tela_elipse(Object t, Object... a) {
        double cx = realArgImg(a, 0), cy = realArgImg(a, 1), rx = realArgImg(a, 2), ry = realArgImg(a, 3);
        int traco = corArg(a, 4, PRETO_PX);
        Integer fundo = corOpcional(a, 5);
        return porForma(t, FormaG.elipse(cx, cy, Math.abs(rx), Math.abs(ry), traco, 1.0, fundo));
    }

    public static Object tela_poligono(Object t, Object... a) {
        double[][] pts = pontosGrafico(argumento(a, 0));
        int traco = corArg(a, 1, PRETO_PX);
        Integer fundo = corOpcional(a, 2);
        return porForma(t, FormaG.poligono(pts, traco, 1.0, fundo));
    }

    public static Object tela_texto(Object t, Object... a) {
        double x = realArgImg(a, 0), y = realArgImg(a, 1);
        String s = textoArg(argumento(a, 2));
        int cor = corArg(a, 3, PRETO_PX);
        double tam = realOuPadrao(a, 4, 14.0);
        return porForma(t, FormaG.texto(x, y, s, cor, tam, "start", false, false));
    }

    public static Object tela_ponto(Object t, Object... a) {
        double x = realArgImg(a, 0), y = realArgImg(a, 1);
        int cor = corArg(a, 2, PRETO_PX);
        return porForma(t, FormaG.elipse(x, y, 1.5, 1.5, null, 0.0, cor));
    }

    public static Object tela_fundo(Object t, Object... a) {
        int c = corDe(argumento(a, 0));
        telaArg(t).fundo = c;
        return null;
    }

    public static Object tela_limpar(Object t, Object... a) {
        telaArg(t).formas.clear();
        return null;
    }

    public static Object tela_largura(Object t, Object... a) {
        return (long) telaArg(t).l;
    }

    public static Object tela_altura(Object t, Object... a) {
        return (long) telaArg(t).a;
    }

    public static Object tela_paraSvg(Object t, Object... a) {
        return telaArg(t).svg();
    }

    public static Object tela_paraTexto(Object t, Object... a) {
        return telaArg(t).braille(60, false);
    }

    public static Object tela_paraImagem(Object t, Object... a) {
        return telaArg(t).imagem();
    }

    public static Object tela_salvar(Object t, Object... a) {
        String c = textoArg(argumento(a, 0));
        salvarDesenho(c, telaArg(t).copia());
        return null;
    }

    public static Object tela_mostrar(Object t, Object... a) {
        mostrarTexto(telaArg(t).braille(60, false));
        return null;
    }

    // gráficos de dados

    static final int[] PALETA_G = {px(0x42, 0x69, 0xd0, 255), px(0xef, 0xb1, 0x18, 255), px(0xff, 0x72, 0x5c, 255),
        px(0x6c, 0xc5, 0xb0, 255), px(0x3c, 0xa9, 0x51, 255), px(0xff, 0x8a, 0xb7, 255), px(0xa4, 0x63, 0xf2, 255),
        px(0x97, 0xbb, 0xf5, 255)};

    static final class SerieG {
        String nome;
        double[] x;
        double[] y;

        SerieG(String nome, double[] x, double[] y) {
            this.nome = nome;
            this.x = x;
            this.y = y;
        }
    }

    static double[] indices(int n) {
        double[] r = new double[n];
        for (int i = 0; i < n; i++) r[i] = i;
        return r;
    }

    /** Um gráfico de dados: barras, linhas, dispersão, pizza ou histograma. */
    static final class Figura implements Nativo {
        String tipo;
        List<String> rotulos = new ArrayList<>();
        double[] bordas = new double[0];
        List<SerieG> series = new ArrayList<>();
        String titulo = "";
        String eixoX = "";
        String eixoY = "";
        Boolean legenda;
        List<Integer> cores = new ArrayList<>();
        double l = 640.0;
        double a = 400.0;

        Figura(String tipo) {
            this.tipo = tipo;
        }

        public String tipoGandr() {
            return "figura";
        }

        @Override
        public String toString() {
            return "<gráfico de " + tipo + (titulo.isEmpty() ? "" : " \"" + titulo + "\"") + ">";
        }

        int cor(int i) {
            if (cores.isEmpty()) return PALETA_G[i % PALETA_G.length];
            return cores.get(i % cores.size());
        }

        boolean mostraLegenda() {
            return legenda != null ? legenda : series.size() > 1 || tipo.equals("pizza");
        }

        boolean xy() {
            return tipo.equals("linhas") || tipo.equals("dispersão");
        }
    }

    /** Marcas "redondas" de um eixo (1, 2 ou 5 vezes uma potência de 10): início, fim e passo. */
    static double[] marcasEixo(double min, double max, int quantas) {
        if (Math.abs(max - min) < 1e-12) {
            if (min == 0.0) {
                min = 0.0;
                max = 1.0;
            } else {
                double a = min - Math.abs(min) * 0.5, b = max + Math.abs(max) * 0.5;
                min = a;
                max = b;
            }
        }
        double bruto = (max - min) / Math.max(quantas, 1);
        double pot = StrictMath.pow(10.0, Math.floor(StrictMath.log10(bruto)));
        double passo = 10.0 * pot;
        for (double m : new double[] {1.0, 2.0, 5.0, 10.0}) {
            if (m * pot >= bruto * 0.999) {
                passo = m * pot;
                break;
            }
        }
        return new double[] {Math.floor(min / passo) * passo, Math.ceil(max / passo) * passo, passo};
    }

    static String rotuloMarca(double v, double passo) {
        String p = fixo(passo, 6);
        while (p.endsWith("0")) p = p.substring(0, p.length() - 1);
        int ponto = p.indexOf('.');
        int casas = ponto < 0 ? 0 : p.length() - ponto - 1;
        String s = fixo(v, casas);
        if (v < 0 || (v == 0 && 1 / v < 0)) {
            if (!s.startsWith("-")) s = "-" + s;
        }
        if (s.startsWith("-") && s.substring(1).chars().allMatch(c -> c == '0' || c == '.')) return s.substring(1);
        return s;
    }

    static double larguraTexto(String t, double tam) {
        return contarChars(t) * tam * 0.6;
    }

    static double[] minMax(double[] vs) {
        double a = Double.POSITIVE_INFINITY, b = Double.NEGATIVE_INFINITY;
        for (double v : vs) {
            a = Math.min(a, v);
            b = Math.max(b, v);
        }
        return new double[] {a, b};
    }

    static double[] todosY(Figura f) {
        int n = 0;
        for (SerieG s : f.series) n += s.y.length;
        double[] r = new double[n];
        int k = 0;
        for (SerieG s : f.series) {
            for (double v : s.y) r[k++] = v;
        }
        return r;
    }

    static double[] todosX(Figura f) {
        int n = 0;
        for (SerieG s : f.series) n += s.x.length;
        double[] r = new double[n];
        int k = 0;
        for (SerieG s : f.series) {
            for (double v : s.x) r[k++] = v;
        }
        return r;
    }

    static DesenhoG figuraDesenho(Figura f) {
        DesenhoG d = new DesenhoG(f.l, f.a, px(255, 255, 255, 255));
        double topo = f.titulo.isEmpty() ? 20.0 : 44.0;
        if (!f.titulo.isEmpty()) {
            d.formas.add(FormaG.texto(f.l / 2.0, 28.0, f.titulo, px(34, 34, 34, 255), 18.0, "middle", false, true));
        }
        List<String> nomesLegenda = new ArrayList<>();
        if (f.tipo.equals("pizza")) {
            double total = 0;
            double[] ys = f.series.isEmpty() ? new double[0] : f.series.get(0).y;
            for (double v : ys) total += v;
            for (int i = 0; i < Math.min(f.rotulos.size(), ys.length); i++) {
                nomesLegenda.add(f.rotulos.get(i) + " (" + numG(ys[i] / total * 100.0) + "%)");
            }
        } else {
            for (SerieG s : f.series) nomesLegenda.add(s.nome);
        }
        double larguraLegenda = 0.0;
        if (f.mostraLegenda()) {
            double m = 0.0;
            for (String n : nomesLegenda) m = Math.max(m, larguraTexto(n, 12.0));
            larguraLegenda = m + 40.0;
            double x = f.l - larguraLegenda + 10.0;
            for (int i = 0; i < nomesLegenda.size(); i++) {
                double y = topo + 10.0 + i * 20.0;
                d.formas.add(FormaG.poligono(new double[][] {{x, y}, {x + 12.0, y}, {x + 12.0, y + 12.0}, {x, y + 12.0}},
                    null, 0.0, f.cor(i)));
                d.texto(x + 18.0, y + 10.5, nomesLegenda.get(i), 12.0, "start");
            }
        }
        double direita = f.l - larguraLegenda - 20.0;
        if (f.tipo.equals("pizza")) {
            pizzaDesenho(f, d, topo, direita);
            return d;
        }
        double base = f.a - (f.eixoX.isEmpty() ? 36.0 : 56.0);
        double[] ty = todosY(f);
        double[] mm = minMax(ty);
        double ymin = mm[0], ymax = mm[1];
        if (ty.length == 0) {
            ymin = 0.0;
            ymax = 1.0;
        }
        if (f.tipo.equals("barras") || f.tipo.equals("histograma")) {
            ymin = Math.min(ymin, 0.0);
            ymax = Math.max(ymax, 0.0);
        }
        double[] my = marcasEixo(ymin, ymax, 5);
        double y0 = my[0], y1 = my[1], py = my[2];
        List<String> rotulosY = new ArrayList<>();
        for (double t = y0; t <= y1 + py * 0.5; t += py) rotulosY.add(rotuloMarca(t, py));
        double maiorRot = 0.0;
        for (String r : rotulosY) maiorRot = Math.max(maiorRot, larguraTexto(r, 12.0));
        double esquerda = maiorRot + (f.eixoY.isEmpty() ? 18.0 : 38.0);
        double largura = Math.max(direita - esquerda, 10.0), altura = Math.max(base - topo, 10.0);
        java.util.function.DoubleUnaryOperator vy = v -> base - (v - y0) / (y1 - y0) * altura;
        for (int i = 0; i < rotulosY.size(); i++) {
            double v = y0 + i * py;
            double y = vy.applyAsDouble(v);
            d.formas.add(FormaG.linha(new double[][] {{esquerda, y}, {esquerda + largura, y}}, px(224, 224, 224, 255), 1.0));
            d.texto(esquerda - 6.0, y + 4.0, rotulosY.get(i), 12.0, "end");
        }
        double x0, x1, pxx;
        boolean categorias;
        if (f.tipo.equals("barras")) {
            x0 = 0.0;
            x1 = Math.max(f.rotulos.size(), 1);
            pxx = 1.0;
            categorias = true;
        } else if (f.tipo.equals("histograma")) {
            double a = f.bordas.length > 0 ? f.bordas[0] : 0.0;
            double b = f.bordas.length > 0 ? f.bordas[f.bordas.length - 1] : 1.0;
            pxx = marcasEixo(a, b, 6)[2];
            x0 = a;
            x1 = b > a ? b : a + 1.0;
            categorias = false;
        } else {
            double[] tx = todosX(f);
            double[] m = tx.length == 0 ? new double[] {0.0, 1.0} : minMax(tx);
            double[] mx = marcasEixo(m[0], m[1], 6);
            x0 = mx[0];
            x1 = mx[1];
            pxx = mx[2];
            categorias = false;
        }
        final double fx0 = x0, fx1 = x1;
        java.util.function.DoubleUnaryOperator vx = v -> esquerda + (v - fx0) / (fx1 - fx0) * largura;
        if (categorias) {
            double banda = largura / Math.max(f.rotulos.size(), 1);
            for (int i = 0; i < f.rotulos.size(); i++) {
                d.texto(esquerda + banda * (i + 0.5), base + 18.0, f.rotulos.get(i), 12.0, "middle");
            }
        } else {
            for (double t = Math.ceil(x0 / pxx) * pxx; t <= x1 + pxx * 1e-9; t += pxx) {
                double x = vx.applyAsDouble(t);
                if (!f.tipo.equals("histograma")) {
                    d.formas.add(FormaG.linha(new double[][] {{x, topo}, {x, base}}, px(240, 240, 240, 255), 1.0));
                }
                d.formas.add(FormaG.linha(new double[][] {{x, base}, {x, base + 5.0}}, px(51, 51, 51, 255), 1.0));
                d.texto(x, base + 18.0, rotuloMarca(t, pxx), 12.0, "middle");
            }
        }
        switch (f.tipo) {
            case "barras" -> {
                double banda = largura / Math.max(f.rotulos.size(), 1);
                double ns = Math.max(f.series.size(), 1);
                double larg = banda * 0.8 / ns;
                for (int k = 0; k < f.series.size(); k++) {
                    double[] ys = f.series.get(k).y;
                    for (int i = 0; i < ys.length; i++) {
                        double x = esquerda + banda * i + banda * 0.1 + larg * k;
                        double ya = vy.applyAsDouble(0.0), yb = vy.applyAsDouble(ys[i]);
                        double tb = Math.min(ya, yb), baixo = Math.max(ya, yb);
                        d.formas.add(FormaG.poligono(new double[][] {{x, tb}, {x + larg, tb}, {x + larg, baixo},
                            {x, baixo}}, null, 0.0, f.cor(k)));
                    }
                }
            }
            case "histograma" -> {
                if (!f.series.isEmpty()) {
                    double[] ys = f.series.get(0).y;
                    for (int i = 0; i < ys.length; i++) {
                        double xa = vx.applyAsDouble(f.bordas[i]), xb = vx.applyAsDouble(f.bordas[i + 1]);
                        double ya = vy.applyAsDouble(0.0), yb = vy.applyAsDouble(ys[i]);
                        d.formas.add(FormaG.poligono(new double[][] {{xa, yb}, {xb, yb}, {xb, ya}, {xa, ya}},
                            px(255, 255, 255, 255), 1.0, f.cor(0)));
                    }
                }
            }
            case "linhas", "dispersão" -> {
                for (int k = 0; k < f.series.size(); k++) {
                    SerieG s = f.series.get(k);
                    int n = Math.min(s.x.length, s.y.length);
                    double[][] pts = new double[n][];
                    for (int i = 0; i < n; i++) pts[i] = new double[] {vx.applyAsDouble(s.x[i]), vy.applyAsDouble(s.y[i])};
                    if (f.tipo.equals("linhas") && pts.length > 1) d.formas.add(FormaG.linha(pts.clone(), f.cor(k), 2.0));
                    double r = f.tipo.equals("linhas") ? 3.0 : 4.0;
                    int alfa = f.tipo.equals("linhas") ? 255 : 210;
                    int c = (f.cor(k) & 0xFFFFFF00) | alfa;
                    for (double[] p : pts) d.formas.add(FormaG.elipse(p[0], p[1], r, r, null, 0.0, c));
                }
            }
            default -> {
            }
        }
        d.formas.add(FormaG.linha(new double[][] {{esquerda, topo}, {esquerda, base}, {esquerda + largura, base}},
            px(51, 51, 51, 255), 1.0));
        if (!f.eixoX.isEmpty()) d.texto(esquerda + largura / 2.0, f.a - 12.0, f.eixoX, 13.0, "middle");
        if (!f.eixoY.isEmpty()) {
            d.formas.add(FormaG.texto(16.0, topo + altura / 2.0, f.eixoY, px(51, 51, 51, 255), 13.0, "middle", true, false));
        }
        return d;
    }

    static void pizzaDesenho(Figura f, DesenhoG d, double topo, double direita) {
        if (f.series.isEmpty()) return;
        double[] ys = f.series.get(0).y;
        double total = 0;
        for (double v : ys) total += v;
        double r = Math.max(Math.min((direita - 20.0) / 2.0, (f.a - topo - 20.0) / 2.0), 10.0);
        double cx = 20.0 + (direita - 20.0) / 2.0, cy = topo + (f.a - topo) / 2.0;
        double ang = -90.0;
        for (int i = 0; i < ys.length; i++) {
            double v = ys[i];
            double fatia = v / total * 360.0;
            if (fatia <= 0.0) continue;
            int passos = Math.max((int) Math.max(0.0, Math.ceil(fatia / 2.0)), 2);
            List<double[]> pts = new ArrayList<>();
            pts.add(new double[] {cx, cy});
            for (int k = 0; k <= passos; k++) {
                double t = Math.toRadians(ang + fatia * k / (double) passos);
                pts.add(new double[] {cx + r * StrictMath.cos(t), cy + r * StrictMath.sin(t)});
            }
            if (fatia >= 359.999) pts.remove(0);
            d.formas.add(FormaG.poligono(pts.toArray(new double[0][]), px(255, 255, 255, 255), 1.5, f.cor(i)));
            if (fatia >= 18.0) {
                double meio = Math.toRadians(ang + fatia / 2.0);
                d.formas.add(FormaG.texto(cx + r * 0.65 * StrictMath.cos(meio), cy + r * 0.65 * StrictMath.sin(meio) + 4.0,
                    numG(v / total * 100.0) + "%", px(255, 255, 255, 255), 12.0, "middle", false, true));
            }
            ang += fatia;
        }
    }

    static final String[] OITAVOS_G = {" ", "▏", "▎", "▍", "▌", "▋", "▊", "▉"};

    static String barraG(double v, double max, int largura) {
        if (max <= 0.0 || v <= 0.0) return "";
        long oitavos = (long) Math.max(0.0, arredondarLonge(v / max * largura * 8.0));
        StringBuilder s = new StringBuilder("█".repeat((int) (oitavos / 8)));
        if (oitavos % 8 != 0) s.append(OITAVOS_G[(int) (oitavos % 8)]);
        return s.toString();
    }

    static String textoBarras(List<String> rotulos, List<SerieG> series) {
        double max = 0.0;
        for (SerieG s : series) {
            for (double v : s.y) max = Math.max(max, Math.abs(v));
        }
        int lr = 0;
        for (String r : rotulos) lr = Math.max(lr, contarChars(r));
        boolean varias = series.size() > 1;
        int ln = 0;
        if (varias) {
            for (SerieG s : series) ln = Math.max(ln, contarChars(s.nome));
        }
        List<String> linhas = new ArrayList<>();
        for (int i = 0; i < rotulos.size(); i++) {
            for (int k = 0; k < series.size(); k++) {
                SerieG s = series.get(k);
                double v = i < s.y.length ? s.y[i] : 0.0;
                String rot = k == 0 ? rotulos.get(i) : "";
                StringBuilder l = new StringBuilder(rot + espacos(lr - contarChars(rot)));
                if (varias) l.append(' ').append(s.nome).append(espacos(ln - contarChars(s.nome)));
                l.append(" │").append(barraG(Math.abs(v), max, 40)).append(' ').append(numG(v));
                linhas.add(l.toString());
            }
        }
        return String.join("\n", linhas);
    }

    static String textoXy(Figura f) {
        int w = 50, h = 12;
        double[] tx = todosX(f), ty = todosY(f);
        List<double[]> todos = new ArrayList<>();
        for (SerieG s : f.series) {
            for (int i = 0; i < Math.min(s.x.length, s.y.length); i++) todos.add(new double[] {s.x[i], s.y[i]});
        }
        if (todos.isEmpty()) return "(sem dados)";
        double xmin = Double.POSITIVE_INFINITY, xmax = Double.NEGATIVE_INFINITY;
        double ymin = Double.POSITIVE_INFINITY, ymax = Double.NEGATIVE_INFINITY;
        for (double[] p : todos) {
            xmin = Math.min(xmin, p[0]);
            xmax = Math.max(xmax, p[0]);
            ymin = Math.min(ymin, p[1]);
            ymax = Math.max(ymax, p[1]);
        }
        double[] my = marcasEixo(ymin, ymax, 4);
        double y0 = my[0], y1 = my[1];
        double x0 = xmax > xmin ? xmin : xmin - 1.0, x1 = xmax > xmin ? xmax : xmax + 1.0;
        BrailleG b = new BrailleG(w * 2, h * 4);
        for (SerieG s : f.series) {
            int n = Math.min(s.x.length, s.y.length);
            double[][] pts = new double[n][];
            for (int i = 0; i < n; i++) {
                pts[i] = new double[] {(s.x[i] - x0) / (x1 - x0) * (w * 2 - 1),
                    (h * 4 - 1) - (s.y[i] - y0) / (y1 - y0) * (h * 4 - 1)};
            }
            if (f.tipo.equals("linhas")) {
                b.caminho(pts, false);
            } else {
                for (double[] p : pts) {
                    b.marcar(p[0], p[1]);
                    b.marcar(p[0] + 1.0, p[1]);
                    b.marcar(p[0], p[1] + 1.0);
                    b.marcar(p[0] + 1.0, p[1] + 1.0);
                }
            }
        }
        List<String> linhas = b.linhas();
        int[] pos = {0, h / 2, h - 1};
        String[] rots = {numG(y1), numG((y0 + y1) / 2.0), numG(y0)};
        int lr = 0;
        for (String r : rots) lr = Math.max(lr, contarChars(r));
        List<String> s = new ArrayList<>();
        for (int i = 0; i < linhas.size(); i++) {
            String r = "";
            for (int k = 0; k < 3; k++) {
                if (pos[k] == i) {
                    r = rots[k];
                    break;
                }
            }
            char marca = r.isEmpty() ? '│' : '┤';
            s.add(semEspacoNoFim(espacos(lr - contarChars(r)) + r + " " + marca + linhas.get(i)));
        }
        s.add(espacos(lr) + " └" + "─".repeat(w));
        String a = numG(x0), b2 = numG(x1);
        int espaco = Math.max(w + 1 - (contarChars(a) + contarChars(b2)), 1);
        s.add(espacos(lr) + "  " + a + espacos(espaco) + b2);
        return String.join("\n", s);
    }

    static String textoPizza(Figura f) {
        if (f.series.isEmpty()) return "";
        double[] ys = f.series.get(0).y;
        double total = 0;
        for (double v : ys) total += v;
        int lr = 0;
        for (String r : f.rotulos) lr = Math.max(lr, contarChars(r));
        List<String> linhas = new ArrayList<>();
        for (int i = 0; i < Math.min(f.rotulos.size(), ys.length); i++) {
            String r = f.rotulos.get(i);
            double p = ys[i] / total * 100.0;
            linhas.add(r + espacos(lr - contarChars(r)) + " │" + barraG(p, 100.0, 30) + " " + numG(p) + "% (" + numG(ys[i])
                + ")");
        }
        return String.join("\n", linhas);
    }

    static String figuraTexto(Figura f) {
        List<String> partes = new ArrayList<>();
        if (!f.titulo.isEmpty()) partes.add(f.titulo);
        if (!f.eixoY.isEmpty() && f.xy()) partes.add("↑ " + f.eixoY);
        switch (f.tipo) {
            case "barras" -> partes.add(textoBarras(f.rotulos, f.series));
            case "histograma" -> {
                List<String> rot = new ArrayList<>();
                for (int i = 0; i + 1 < f.bordas.length; i++) {
                    String fecha = i + 2 == f.bordas.length ? "]" : ")";
                    rot.add("[" + numG(f.bordas[i]) + ", " + numG(f.bordas[i + 1]) + fecha);
                }
                partes.add(textoBarras(rot, f.series));
            }
            case "pizza" -> partes.add(textoPizza(f));
            default -> partes.add(textoXy(f));
        }
        if (!f.eixoX.isEmpty() && (f.xy() || f.tipo.equals("histograma"))) partes.add("→ " + f.eixoX);
        if (f.mostraLegenda() && f.xy()) {
            List<String> nomes = new ArrayList<>();
            for (SerieG s : f.series) nomes.add(s.nome);
            partes.add("séries: " + String.join(", ", nomes));
        }
        return String.join("\n", partes);
    }

    static Figura figArg(Object v) {
        if (v instanceof Figura f) return f;
        throw new ErroDeTipo("esperava gráfico, mas recebeu " + tipoDe(v));
    }

    static double[] numerosG(Object v, String oQue) {
        if (v == null) throw erroGrafico("faltam " + oQue);
        List<Object> vals = valoresDe(v);
        if (vals == null) throw erroGrafico(oQue + " precisam ser um vetor de números, mas recebeu " + tipoDe(v));
        double[] r = new double[vals.size()];
        for (int i = 0; i < r.length; i++) {
            Object x = vals.get(i);
            if ((x instanceof Long || x instanceof Double) && Double.isFinite(((Number) x).doubleValue())) {
                r[i] = ((Number) x).doubleValue();
            } else {
                throw erroGrafico(oQue + ": a posição " + i + " tem " + exibir(x, true, new IdentityHashMap<>())
                    + ", que não é um número");
            }
        }
        return r;
    }

    static void mesmoTamanho(int a, int b, String oQue) {
        if (a != b) throw erroGrafico(oQue + " têm tamanhos diferentes: " + a + " e " + b);
    }

    static String nomeRotulo(Object v) {
        return v instanceof String t ? t : texto(v);
    }

    /** Rótulos e valores de barras e pizza: dois vetores ou um dicionário. */
    static Object[] rotulosValores(Object[] a) {
        if (a.length > 0 && a[0] instanceof Map<?, ?> d && argumento(a, 1) == null) {
            List<String> rot = new ArrayList<>();
            List<Object> vals = new ArrayList<>();
            for (Map.Entry<?, ?> e : d.entrySet()) {
                rot.add(nomeRotulo(e.getKey()));
                vals.add(e.getValue());
            }
            return new Object[] {rot, numerosG(vals, "os valores")};
        }
        if (a.length > 0 && argumento(a, 1) != null) {
            List<Object> r = a[0] == null ? null : valoresDe(a[0]);
            if (r == null) throw erroGrafico("os rótulos precisam ser um vetor");
            List<String> rot = new ArrayList<>();
            for (Object x : r) rot.add(nomeRotulo(x));
            double[] vals = numerosG(argumento(a, 1), "os valores");
            mesmoTamanho(rot.size(), vals.length, "os rótulos e os valores");
            return new Object[] {rot, vals};
        }
        throw erroGrafico("o gráfico precisa dos rótulos e dos valores");
    }

    @SuppressWarnings("unchecked")
    public static Object grafico_barras(Object... a) {
        Object[] rv = rotulosValores(a);
        double[] vals = (double[]) rv[1];
        Figura f = new Figura("barras");
        f.series.add(new SerieG("valores", indices(vals.length), vals));
        f.rotulos = (List<String>) rv[0];
        return f;
    }

    @SuppressWarnings("unchecked")
    public static Object grafico_pizza(Object... a) {
        Object[] rv = rotulosValores(a);
        double[] vals = (double[]) rv[1];
        double soma = 0;
        boolean negativo = false;
        for (double v : vals) {
            soma += v;
            negativo |= v < 0.0;
        }
        if (negativo || soma <= 0.0) {
            throw erroGrafico("as fatias da pizza precisam de valores positivos (e a soma maior que zero)");
        }
        Figura f = new Figura("pizza");
        f.series.add(new SerieG("valores", new double[0], vals));
        f.rotulos = (List<String>) rv[0];
        return f;
    }

    public static Object grafico_linhas(Object... a) {
        double[] x, y;
        if (argumento(a, 1) != null) {
            x = numerosG(argumento(a, 0), "os valores de x");
            y = numerosG(argumento(a, 1), "os valores de y");
        } else {
            y = numerosG(argumento(a, 0), "os valores");
            x = indices(y.length);
        }
        mesmoTamanho(x.length, y.length, "x e y");
        Figura f = new Figura("linhas");
        f.series.add(new SerieG("y", x, y));
        return f;
    }

    public static Object grafico_dispersao(Object... a) {
        double[] x = numerosG(argumento(a, 0), "os valores de x");
        double[] y = numerosG(argumento(a, 1), "os valores de y");
        mesmoTamanho(x.length, y.length, "x e y");
        Figura f = new Figura("dispersão");
        f.series.add(new SerieG("y", x, y));
        return f;
    }

    public static Object grafico_histograma(Object... a) {
        double[] vals = numerosG(argumento(a, 0), "os valores");
        if (vals.length == 0) throw erroGrafico("o histograma precisa de pelo menos um valor");
        long faixas = argumento(a, 1) == null ? 10 : inteiroArg(a[1]);
        if (faixas < 1 || faixas > 1000) {
            throw erroGrafico("o número de faixas precisa ficar entre 1 e 1000 (recebeu " + faixas + ")");
        }
        int n = (int) faixas;
        double[] mm = minMax(vals);
        double min = mm[0], max = mm[1];
        if (!(max > min)) {
            min -= 0.5;
            max += 0.5;
        }
        double passo = (max - min) / n;
        double[] bordas = new double[n + 1];
        for (int i = 0; i <= n; i++) bordas[i] = min + passo * i;
        double[] cont = new double[n];
        for (double v : vals) cont[(int) Math.min((long) Math.max(0.0, (v - min) / passo), n - 1)] += 1.0;
        Figura f = new Figura("histograma");
        f.series.add(new SerieG("contagem", new double[0], cont));
        f.bordas = bordas;
        return f;
    }

    public static Object figura_titulo(Object t, Object... a) {
        String s = textoArg(argumento(a, 0));
        figArg(t).titulo = s;
        return t;
    }

    public static Object figura_eixos(Object t, Object... a) {
        String x = textoArg(argumento(a, 0));
        String y = argumento(a, 1) == null ? null : textoArg(a[1]);
        Figura f = figArg(t);
        f.eixoX = x;
        if (y != null) f.eixoY = y;
        return t;
    }

    public static Object figura_legenda(Object t, Object... a) {
        Object v = argumento(a, 0);
        Figura f = figArg(t);
        if (v == null) {
            f.legenda = true;
        } else if (v instanceof Boolean b) {
            f.legenda = b;
        } else {
            List<Object> nomes = valoresDe(v);
            if (nomes == null) throw erroGrafico("legenda recebe um lógico ou um vetor com os nomes das séries");
            for (int i = 0; i < Math.min(nomes.size(), f.series.size()); i++) f.series.get(i).nome = nomeRotulo(nomes.get(i));
            f.legenda = true;
        }
        return t;
    }

    public static Object figura_serie(Object t, Object... a) {
        String nome = textoArg(argumento(a, 0));
        Object va = argumento(a, 1), vb = argumento(a, 2);
        Figura f = figArg(t);
        SerieG s;
        switch (f.tipo) {
            case "barras" -> {
                double[] y = numerosG(va, "os valores");
                mesmoTamanho(f.rotulos.size(), y.length, "os rótulos e os valores");
                s = new SerieG(nome, indices(y.length), y);
            }
            case "linhas", "dispersão" -> {
                double[] x, y;
                if (vb != null) {
                    x = numerosG(va, "os valores de x");
                    y = numerosG(vb, "os valores de y");
                } else if (f.tipo.equals("linhas")) {
                    y = numerosG(va, "os valores");
                    x = !f.series.isEmpty() && f.series.get(0).x.length == y.length ? f.series.get(0).x.clone()
                        : indices(y.length);
                } else {
                    throw erroGrafico("a série da dispersão precisa de x e de y");
                }
                mesmoTamanho(x.length, y.length, "x e y");
                s = new SerieG(nome, x, y);
            }
            default -> throw erroGrafico("o gráfico de " + f.tipo + " tem uma série só");
        }
        if (f.series.size() == 1 && (f.series.get(0).nome.equals("y") || f.series.get(0).nome.equals("valores"))) {
            f.series.get(0).nome = "série 1";
        }
        f.series.add(s);
        return t;
    }

    public static Object figura_cores(Object t, Object... a) {
        Object v = argumento(a, 0);
        Figura f = figArg(t);
        List<Object> lista = v == null ? null : valoresDe(v);
        if (lista == null) throw erroGrafico("cores recebe um vetor de cores");
        List<Integer> cs = new ArrayList<>();
        for (Object c : lista) cs.add(corDe(c));
        f.cores = cs;
        return t;
    }

    public static Object figura_tamanho(Object t, Object... a) {
        double l = tamanhoGrafico(a, 0, 640, "a largura");
        double h = tamanhoGrafico(a, 1, 400, "a altura");
        Figura f = figArg(t);
        f.l = l;
        f.a = h;
        return t;
    }

    public static Object figura_paraSvg(Object t, Object... a) {
        return figuraDesenho(figArg(t)).svg();
    }

    public static Object figura_paraTexto(Object t, Object... a) {
        return figuraTexto(figArg(t));
    }

    public static Object figura_paraImagem(Object t, Object... a) {
        return figuraDesenho(figArg(t)).imagem();
    }

    public static Object figura_salvar(Object t, Object... a) {
        String c = textoArg(argumento(a, 0));
        salvarDesenho(c, figuraDesenho(figArg(t)));
        return null;
    }

    public static Object figura_mostrar(Object t, Object... a) {
        mostrarTexto(figuraTexto(figArg(t)));
        return null;
    }

    public static String tempo_data() {
        return formatarData(new Data(System.currentTimeMillis(), 0), "dd/mm/aaaa");
    }

    /** A hora atual como hh:mm:ss (horário UTC), como no Gandr. */
    public static String tempo_hora() {
        return formatarData(new Data(System.currentTimeMillis(), 0), "hh:mi:ss");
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

    public static String sistema_variavel(String nome) {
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
        throw new ErroAritmetico("a letra \"" + g + "\" não cabe num char do Java; use grafemas() para ter cada letra como texto");
    }

    public static long texto_tamanho(String t) {
        return simples(t) ? t.length() : graf(t).size();
    }

    public static boolean texto_vazio(String t) {
        return t.isEmpty();
    }

    public static String texto_maiusculo(String t) {
        return t.toUpperCase();
    }

    public static String texto_minusculo(String t) {
        return t.toLowerCase();
    }

    public static String texto_tudoMaiusculo(String t) {
        return t.toUpperCase();
    }

    public static String texto_tudoMinusculo(String t) {
        return t.toLowerCase();
    }

    public static String texto_aparar(String t) {
        return t.strip();
    }

    public static String texto_apararInicio(String t) {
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

    public static boolean texto_contem(String t, String parte) {
        return t.contains(parte);
    }

    public static boolean texto_comecaCom(String t, String p) {
        return t.startsWith(p);
    }

    public static boolean texto_terminaCom(String t, String p) {
        return t.endsWith(p);
    }

    public static String texto_substituir(String t, String antigo, String novo) {
        if (antigo.isEmpty()) {
            throw new ErroAritmetico("substituir: o texto a procurar está vazio");
        }
        return t.replace(antigo, novo);
    }

    public static String texto_substituirTodos(String t, Object expressao, Function<Object, Object> novo) {
        return texto_substituirTodos(t, expressao, (Object) novo);
    }

    public static String texto_substituirTodos(String t, Object expressao, Object novo) {
        if (!(expressao instanceof String e)) {
            return regex_substituirTodos(comoRegex(expressao), t, novo);
        }
        if (e.isEmpty()) {
            throw new ErroAritmetico("substituirTodos: o texto a procurar está vazio");
        }
        if (novo instanceof String s) {
            return t.replace(e, s);
        }
        return regex_substituirTodos(new Regex(java.util.regex.Pattern.quote(e), ""), t, novo);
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
        if (n < 0) {
            throw new ErroAritmetico("repetir um número negativo de vezes: " + n);
        }
        if ((double) t.getBytes(java.nio.charset.StandardCharsets.UTF_8).length * n > 100_000_000) {
            throw new ErroAritmetico("o texto repetido ficaria grande demais");
        }
        return t.isEmpty() ? "" : t.repeat((int) n);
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

    public static Long texto_encontrarUltimo(String t, String parte) {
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

    public static boolean texto_eNumero(String t) {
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

    public static Tupla3<String, String, String> texto_particao(String t, String sep) {
        if (sep.isEmpty()) {
            throw new ErroAritmetico("partição: o separador está vazio");
        }
        int i = t.indexOf(sep);
        if (i < 0) {
            return new Tupla3<>(t, "", "");
        }
        return new Tupla3<>(t.substring(0, i), sep, t.substring(i + sep.length()));
    }

    public static String texto_centralizar(String t, long largura) {
        return texto_centralizar(t, largura, null);
    }

    private static String preencher(String t, long largura, String p, boolean esquerda, boolean direita) {
        String c = p(p, " ");
        int letras = graf(c).size();
        if (letras != 1) {
            throw new ErroAritmetico("o preenchimento precisa ser um caractere só, mas " + aspas(c) + " tem " + letras);
        }
        long falta = largura - graf(t).size();
        if (falta <= 0) {
            return t;
        }
        if (largura > 10_000_000) {
            throw new ErroAritmetico("largura grande demais");
        }
        int antes = (int) (esquerda && direita ? falta / 2 : esquerda ? falta : 0);
        return c.repeat(antes) + t + c.repeat((int) falta - antes);
    }

    public static String texto_centralizar(String t, long largura, String p) {
        return preencher(t, largura, p, true, true);
    }

    public static String texto_preencherEsquerda(String t, long largura) {
        return texto_preencherEsquerda(t, largura, null);
    }

    public static String texto_preencherEsquerda(String t, long largura, String p) {
        return preencher(t, largura, p, true, false);
    }

    public static String texto_preencherDireita(String t, long largura) {
        return texto_preencherDireita(t, largura, null);
    }

    public static String texto_preencherDireita(String t, long largura, String p) {
        return preencher(t, largura, p, false, true);
    }

    public static boolean texto_eLetra(String t) {
        return !t.isEmpty() && t.codePoints().allMatch(Character::isLetter);
    }

    public static boolean texto_eDigito(String t) {
        return !t.isEmpty() && t.chars().allMatch(c -> c >= '0' && c <= '9');
    }

    public static boolean texto_eEspaco(String t) {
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
        if (!larg.matches("[0-9]{0,9}")) {
            throw new ErroAritmetico("formatar: largura inválida em {:" + e + "}");
        }
        int largura = larg.isEmpty() ? 0 : Integer.parseInt(larg);
        String s;
        if (casas != null) {
            if (!numero) {
                throw new ErroDeTipo("formatar: casas decimais só valem para números");
            }
            if (!casas.matches("[0-9]{1,9}")) {
                throw new ErroAritmetico("formatar: casas inválidas em {:" + e + "}");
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
                if (f < 0) {
                    throw new ErroAritmetico("formatar: `{` sem o `}` que fecha");
                }
                String dentro = modelo.substring(i + 1, f);
                int dp = dentro.indexOf(':');
                String pos = (dp >= 0 ? dentro.substring(0, dp) : dentro).strip();
                if (!pos.matches("[0-9]{0,9}")) {
                    throw new ErroAritmetico("formatar: {" + dentro + "} não é uma posição válida");
                }
                int idx = pos.isEmpty() ? k++ : Integer.parseInt(pos);
                int n = valores.length;
                if (idx >= n) {
                    throw new ErroAritmetico("formatar: o modelo pede o valor " + idx + ", mas só " + n
                            + (n == 1 ? " foi passado" : " foram passados"));
                }
                s.append(dp >= 0 ? aplicarEspec(valores[idx], dentro.substring(dp + 1)) : texto(valores[idx]));
                i = f;
            } else if (c == '}') {
                throw new ErroAritmetico("formatar: `}` sem o `{` que abre");
            } else {
                s.append(c);
            }
        }
        return s.toString();
    }

    public static boolean texto_corresponde(String t, Object e) {
        return regex_corresponde(comoRegex(e), t);
    }

    public static Correspondencia texto_buscar(String t, Object e) {
        return regex_buscar(comoRegex(e), t);
    }

    public static List<String> texto_buscarTodos(String t, Object e) {
        List<String> r = new ArrayList<>();
        for (Correspondencia c : regex_buscarTodos(comoRegex(e), t)) {
            r.add(c.texto);
        }
        return r;
    }

    // caractere
    public static boolean caractere_eLetra(char c) {
        return Character.isLetter(c);
    }

    public static boolean caractere_eDigito(char c) {
        return c >= '0' && c <= '9';
    }

    public static boolean caractere_eEspaco(char c) {
        return Character.isWhitespace(c);
    }

    public static char caractere_maiusculo(char c) {
        return Character.toUpperCase(c);
    }

    public static char caractere_minusculo(char c) {
        return Character.toLowerCase(c);
    }

    public static long caractere_codigo(char c) {
        return c;
    }

    public static long caractere_comparar(char a, char b) {
        return Integer.signum(Character.compare(a, b));
    }

    // inteiro
    public static long inteiro_comparar(long a, long b) {
        return Long.compare(a, b);
    }

    public static boolean inteiro_ePar(long n) {
        return n % 2 == 0;
    }

    public static boolean inteiro_eImpar(long n) {
        return n % 2 != 0;
    }

    public static boolean inteiro_ePrimo(long n) {
        return matematica_ePrimo(n);
    }

    public static long inteiro_absoluto(long n) {
        return Math.abs(n);
    }

    public static String inteiro_paraBinario(long n) {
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
        return casas == null ? Long.toString(n) : formatar((double) n, casas);
    }

    public static double inteiro_raiz(long n) {
        return raiz(n);
    }

    public static long inteiro_potencia(long b, long e) {
        if (e < 0) {
            throw new ErroAritmetico("expoente negativo em potência de inteiros: " + b + ".potencia(" + e + ")");
        }
        return potencia(b, e);
    }

    public static long inteiro_mdc(long a, long b) {
        return matematica_mdc(a, b);
    }

    public static long inteiro_mmc(long a, long b) {
        return matematica_mmc(a, b);
    }

    public static long inteiro_limitar(long n, long min, long max) {
        if (min > max) {
            throw new ErroAritmetico("limitar(" + min + ", " + max + "): o mínimo é maior que o máximo");
        }
        return Math.max(min, Math.min(max, n));
    }

    public static long inteiro_arredondar(long n) {
        return n;
    }

    public static long inteiro_arredondar(long n, Long casas) {
        if (casas == null || casas >= 0) {
            return n;
        }
        BigInteger f = BigInteger.TEN.pow((int) Math.min(18, -casas));
        BigInteger meia = f.shiftRight(1);
        BigInteger r = BigInteger.valueOf(n).add(n >= 0 ? meia : meia.negate());
        return r.divide(f).multiply(f).longValueExact();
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

    public static boolean inteiro_eFinito(long n) {
        return true;
    }

    public static boolean inteiro_eNaN(long n) {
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
        return paraInteiro(Math.floor(x), "arredondarParaBaixo");
    }

    public static long real_arredondarParaCima(double x) {
        return paraInteiro(Math.ceil(x), "arredondarParaCima");
    }

    public static long real_truncar(double x) {
        return paraInteiro(cortado(x), "truncar");
    }

    public static double real_absoluto(double x) {
        return Math.abs(x);
    }

    public static String real_formatar(double x) {
        return formatar(x);
    }

    public static String real_formatar(double x, Long casas) {
        return formatar(x, casas);
    }

    public static double real_raiz(double x) {
        return raiz(x);
    }

    public static double real_potencia(double b, double e) {
        return Math.pow(b, e);
    }

    public static boolean real_eFinito(double x) {
        return Double.isFinite(x);
    }

    public static boolean real_eNaN(double x) {
        return Double.isNaN(x);
    }

    public static double real_limitar(double x, double min, double max) {
        if (!(min <= max)) {
            throw new ErroAritmetico("limitar(" + texto(min) + ", " + texto(max) + "): o mínimo é maior que o máximo");
        }
        return Math.max(min, Math.min(max, x));
    }

    public static String real_paraBinario(double x) {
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
        if (pos < 0 || pos > n) {
            throw new ErroDeIndice("posição " + pos + " inválida para inserir: o vetor tem " + n
                    + " elementos (posições 0 a " + n + ")");
        }
        v.add((int) pos, item);
    }

    private static ErroDeIndice fora(long i, int n, String oque) {
        String faixa = n == 0 ? "o " + oque + " está vazio"
                : "o " + oque + " tem " + n + " elemento" + (n == 1 ? "" : "s") + " (posições 0 a " + (n - 1) + ")";
        return new ErroDeIndice("posição " + i + " fora dos limites: " + faixa);
    }

    public static <T> T vetor_remover(List<T> v, long pos) {
        if (pos < 0 || pos >= v.size()) {
            throw new ErroDeIndice("posição " + pos + " fora dos limites: o vetor tem " + v.size() + " elementos");
        }
        return v.remove((int) pos);
    }

    public static <T> T vetor_removerUltimo(List<T> v) {
        if (v.isEmpty()) {
            throw vazia("removerUltimo");
        }
        return v.remove(v.size() - 1);
    }

    public static <T> T vetor_removerPrimeiro(List<T> v) {
        if (v.isEmpty()) {
            throw vazia("removerPrimeiro");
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

    public static <T> boolean vetor_contem(List<T> v, Object item) {
        return vetor_inclui(v, item);
    }

    public static <T> Long vetor_indice(List<T> v, Object item) {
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
            throw vazia("primeiro");
        }
        return v.get(0);
    }

    public static <T> T vetor_ultimo(List<T> v) {
        if (v.isEmpty()) {
            throw vazia("ultimo");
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

    public static Object vetor_somar(Object v) {
        return somar(v);
    }

    public static double vetor_media(Object v) {
        if (!(v instanceof List<?> l)) throw errado("esperava vetor", v);
        if (l.isEmpty()) throw vazia("media");
        return comoReal(somar(v)) / l.size();
    }

    public static double vetor_somarReais(List<Double> v) {
        return somarReais(v);
    }

    public static <T> T vetor_maximo(List<T> v) {
        return maximo(v);
    }

    public static <T> T vetor_minimo(List<T> v) {
        return minimo(v);
    }

    public static double vetor_media(List<Long> v) {
        if (v.isEmpty()) {
            throw vazia("media");
        }
        return (double) somar(v) / v.size();
    }

    public static double vetor_mediaReais(List<Double> v) {
        if (v.isEmpty()) {
            throw vazia("media");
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

    public static <T> Long vetor_buscaBinaria(List<T> v, T item) {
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

    public static <T> List<T> vetor_unicos(List<T> v) {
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

    public static <T, K> Map<K, List<T>> vetor_agruparPor(List<T> v, Function<? super T, ? extends K> chave) {
        return vetor_agrupar(v, chave);
    }

    public static <T> List<T> vetor_distintos(List<T> v) {
        return vetor_unicos(v);
    }

    public static <T> List<T> vetor_distintosPor(List<T> v, Function<? super T, ?> chave) {
        List<T> r = new ArrayList<>();
        List<Object> vistos = new ArrayList<>();
        for (T x : v) {
            Object k = chave.apply(x);
            if (!vetor_inclui(vistos, k)) {
                vistos.add(k);
                r.add(x);
            }
        }
        return r;
    }

    public static <T> List<T> vetor_uniao(List<T> v, List<? extends T> outro) {
        List<T> r = new ArrayList<>(v);
        r.addAll(outro);
        return vetor_unicos(r);
    }

    public static <T> List<T> vetor_intersecao(List<T> v, List<?> outro) {
        List<T> r = new ArrayList<>();
        for (T x : v) {
            if (vetor_inclui(outro, x)) {
                r.add(x);
            }
        }
        return vetor_unicos(r);
    }

    public static <T> List<T> vetor_exceto(List<T> v, List<?> outro) {
        List<T> r = new ArrayList<>();
        for (T x : v) {
            if (!vetor_inclui(outro, x)) {
                r.add(x);
            }
        }
        return vetor_unicos(r);
    }

    public static <T> List<T> vetor_ordenadoPor(List<T> v, Function<? super T, ?> chave) {
        return ordenado(v, chave);
    }

    public static <T> List<T> vetor_ordenadoPorDecrescente(List<T> v, Function<? super T, ?> chave) {
        List<T> r = new ArrayList<>(v);
        r.sort((a, b) -> ORDEM.compare(chave.apply(b), chave.apply(a)));
        return r;
    }

    private static int quantidade(long n, int tamanho, String nome) {
        if (n < 0) {
            throw new ErroAritmetico(nome + ": a quantidade não pode ser negativa, mas é " + n);
        }
        return (int) Math.min(n, tamanho);
    }

    public static <T> List<T> vetor_pegar(List<T> v, long n) {
        return new ArrayList<>(v.subList(0, quantidade(n, v.size(), "pegar")));
    }

    public static <T> List<T> vetor_pular(List<T> v, long n) {
        return new ArrayList<>(v.subList(quantidade(n, v.size(), "pular"), v.size()));
    }

    private static <T> int prefixo(List<T> v, Function<? super T, Boolean> f) {
        int n = 0;
        while (n < v.size() && f.apply(v.get(n))) {
            n++;
        }
        return n;
    }

    public static <T> List<T> vetor_pegarEnquanto(List<T> v, Function<? super T, Boolean> f) {
        return new ArrayList<>(v.subList(0, prefixo(v, f)));
    }

    public static <T> List<T> vetor_pularEnquanto(List<T> v, Function<? super T, Boolean> f) {
        return new ArrayList<>(v.subList(prefixo(v, f), v.size()));
    }

    public static <T> T vetor_maximoPor(List<T> v, Function<? super T, ?> chave) {
        return extremoPorChave(v, chave, true);
    }

    public static <T> T vetor_minimoPor(List<T> v, Function<? super T, ?> chave) {
        return extremoPorChave(v, chave, false);
    }

    public static <T> long vetor_contarQuando(List<T> v, Function<? super T, Boolean> f) {
        long n = 0;
        for (T x : v) {
            if (f.apply(x)) {
                n++;
            }
        }
        return n;
    }

    public static List<Object> vetor_achatar(List<?> v) {
        List<Object> r = new ArrayList<>();
        for (Object x : v) {
            if (x instanceof List<?> l) {
                r.addAll(l);
            } else {
                r.add(x);
            }
        }
        return r;
    }

    public static <T, U> List<U> vetor_mapearEAchatar(List<T> v, Function<? super T, ? extends List<? extends U>> f) {
        List<U> r = new ArrayList<>();
        for (T x : v) {
            r.addAll(f.apply(x));
        }
        return r;
    }

    public static <T, K> Map<K, T> vetor_paraDicionario(List<T> v, Function<? super T, ? extends K> chave) {
        return vetor_paraDicionario(v, chave, x -> x);
    }

    public static <T, K, V> Map<K, V> vetor_paraDicionario(
            List<T> v, Function<? super T, ? extends K> chave, Function<? super T, ? extends V> valor) {
        Map<K, V> d = new LinkedHashMap<>();
        for (T x : v) {
            K k = chave.apply(x);
            if (d.containsKey(k)) {
                throw new ErroAritmetico("paraDicionário: a chave `" + texto(k) + "` aparece mais de uma vez");
            }
            d.put(k, valor.apply(x));
        }
        return d;
    }

    private static int positivo(long n, String oQue) {
        if (n <= 0) {
            throw new ErroAritmetico(oQue + " precisa ser maior que zero, mas é " + n);
        }
        return (int) Math.min(n, Integer.MAX_VALUE);
    }

    public static <T> List<List<T>> vetor_janelas(List<T> v, long n) {
        int k = positivo(n, "o tamanho da janela");
        List<List<T>> r = new ArrayList<>();
        for (int i = 0; i <= v.size() - k; i++) {
            r.add(new ArrayList<>(v.subList(i, i + k)));
        }
        return r;
    }

    public static <T> List<List<T>> vetor_pedacos(List<T> v, long n) {
        int k = positivo(n, "o tamanho do pedaço");
        List<List<T>> r = new ArrayList<>();
        for (int i = 0; i < v.size(); i += Math.min(k, v.size())) {
            r.add(new ArrayList<>(v.subList(i, Math.min(v.size() - i, k) + i)));
        }
        return r;
    }

    public static <T, U> List<Tupla2<T, U>> vetor_zipar(List<T> v, List<U> o) {
        return zipar(v, o);
    }

    public static <T> T vetor_encontrar(List<T> v, Function<? super T, Boolean> f) {
        return encontrar(v, f);
    }

    public static <T> Long vetor_encontrarIndice(List<T> v, Function<? super T, Boolean> f) {
        return encontrarIndice(v, f);
    }

    public static <T> T vetor_encontrarUltimo(List<T> v, Function<? super T, Boolean> f) {
        return encontrarUltimo(v, f);
    }

    public static <T> Long vetor_encontrarUltimoIndice(List<T> v, Function<? super T, Boolean> f) {
        return encontrarUltimoIndice(v, f);
    }

    public static <T> void vetor_paraCada(List<T> v, Consumer<? super T> f) {
        paraCada(v, f);
    }

    @SafeVarargs
    public static <T> List<T> vetor_encaixar(List<T> v, long inicio, long quantidade, T... novos) {
        if (quantidade < 0) {
            throw new ErroAritmetico("encaixar: quantidade negativa (" + quantidade + ")");
        }
        int n = v.size();
        int a = limite(n, inicio, 0);
        int b = (int) Math.min(n, a + Math.min(n, quantidade));
        List<T> removidos = new ArrayList<>(v.subList(a, b));
        v.subList(a, b).clear();
        v.addAll(a, Arrays.asList(novos));
        return removidos;
    }

    // dicionário
    public static long dicionario_tamanho(Map<?, ?> d) {
        return d.size();
    }

    public static boolean dicionario_vazio(Map<?, ?> d) {
        return d.isEmpty();
    }

    public static <K, V> List<K> dicionario_chaves(Map<K, V> d) {
        return new ArrayList<>(d.keySet());
    }

    public static <K, V> List<V> dicionario_valores(Map<K, V> d) {
        return new ArrayList<>(d.values());
    }

    public static <K, V> List<Tupla2<K, V>> dicionario_itens(Map<K, V> d) {
        return pares(d);
    }

    public static <K, V> boolean dicionario_contem(Map<K, V> d, Object chave) {
        return d.containsKey(chave);
    }

    public static <K, V> V dicionario_obter(Map<K, V> d, Object chave) {
        return d.get(chave);
    }

    public static <K, V> V dicionario_obter(Map<K, V> d, Object chave, V seAusente) {
        return d.containsKey(chave) ? d.get(chave) : seAusente;
    }

    public static <K, V> boolean dicionario_remover(Map<K, V> d, Object chave) {
        if (d.containsKey(chave)) {
            d.remove(chave);
            return true;
        }
        return false;
    }

    public static <K, V> void dicionario_limpar(Map<K, V> d) {
        d.clear();
    }

    public static <K, V> Map<K, V> dicionario_mesclar(Map<K, V> d, Map<? extends K, ? extends V> o) {
        Map<K, V> r = new LinkedHashMap<>(d);
        r.putAll(o);
        return r;
    }

    public static <K, V> Map<K, V> dicionario_concatenar(Map<K, V> d, Map<? extends K, ? extends V> o) {
        return dicionario_mesclar(d, o);
    }

    public static <K, V> V dicionario_definirSeAusente(Map<K, V> d, K chave, V valor) {
        if (!d.containsKey(chave)) {
            d.put(chave, valor);
        }
        return d.get(chave);
    }

    public static <K, V> long dicionario_contar(Map<K, V> d, Object valor) {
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
        c.add(fixo(item, " não pode entrar num conjunto "));
    }

    /** Um real e as coleções mudam ou não têm igualdade exata: não servem de chave. */
    static <T> T fixo(T x, String motivo) {
        if (x instanceof Double || x instanceof Float || x instanceof Collection<?> || x instanceof Map<?, ?>) {
            throw new ErroDeTipo(tipoDe(x) + motivo + "(só valores que não mudam: números, textos, tuplas, registros)");
        }
        return x;
    }

    public static <T> boolean conjunto_remover(Set<T> c, Object item) {
        return c.remove(item);
    }

    public static <T> boolean conjunto_contem(Set<T> c, Object item) {
        return c.contains(item);
    }

    public static <T> Set<T> conjunto_uniao(Set<T> a, Set<? extends T> b) {
        Set<T> r = new LinkedHashSet<>(a);
        r.addAll(b);
        return r;
    }

    public static <T> Set<T> conjunto_intersecao(Set<T> a, Set<?> b) {
        Set<T> r = new LinkedHashSet<>(a);
        r.retainAll(b);
        return r;
    }

    public static <T> Set<T> conjunto_diferenca(Set<T> a, Set<?> b) {
        Set<T> r = new LinkedHashSet<>(a);
        r.removeAll(b);
        return r;
    }

    public static <T> Set<T> conjunto_diferencaSimetrica(Set<T> a, Set<T> b) {
        Set<T> r = conjunto_diferenca(a, b);
        r.addAll(conjunto_diferenca(b, a));
        return r;
    }

    public static <T> boolean conjunto_eSubconjunto(Set<T> a, Set<?> b) {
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
        if (e instanceof Regex r) {
            return r;
        }
        if (!(e instanceof String s)) {
            throw errado("esperava uma expressão regular (regex) ou um texto com o padrão", e);
        }
        return new Regex(s, "");
    }

    public static boolean regex_corresponde(Regex r, String alvo) {
        return r.p.matcher(alvo).matches();
    }

    public static Correspondencia regex_buscar(Regex r, String alvo) {
        java.util.regex.Matcher m = r.p.matcher(alvo);
        return m.find() ? new Correspondencia(m, r, alvo) : null;
    }

    public static List<Correspondencia> regex_buscarTodos(Regex r, String alvo) {
        List<Correspondencia> v = new ArrayList<>();
        java.util.regex.Matcher m = r.p.matcher(alvo);
        while (m.find()) {
            v.add(new Correspondencia(m, r, alvo));
        }
        return v;
    }

    @SuppressWarnings("unchecked")
    /** A troca feita por uma função, que recebe cada correspondência. */
    public static String regex_substituirTodos(Regex r, String alvo, Function<Object, Object> novo) {
        return regex_substituirTodos(r, alvo, (Object) novo);
    }

    @SuppressWarnings("unchecked")
    public static String regex_substituirTodos(Regex r, String alvo, Object novo) {
        if (!(novo instanceof String || novo instanceof Function<?, ?>)) {
            throw errado("o substituto precisa ser um texto ou uma função", novo);
        }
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
                    if (j == i + 1) throw new Erro("expressão regular inválida: $" + d + " se refere a um grupo que não existe");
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
                            throw new Erro("expressão regular inválida: não existe grupo chamado `" + nome + "` para $" + d + nome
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

    public static String regex_padrao(Regex r) {
        return r.padrao;
    }

    public static String regex_opcoes(Regex r) {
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

    public static String correspondencia_texto(Correspondencia c) {
        return c.texto;
    }

    public static long correspondencia_inicio(Correspondencia c) {
        return c.inicio;
    }

    public static long correspondencia_fim(Correspondencia c) {
        return c.fim;
    }

    public static String correspondencia_grupo(Correspondencia c) {
        return c.texto;
    }

    public static String correspondencia_grupo(Correspondencia c, Object qual) {
        if (qual == null) {
            return c.texto;
        }
        if (qual instanceof String nome) {
            if (!c.nomeados.containsKey(nome)) {
                throw new ErroDeChave("não existe grupo chamado " + aspas(nome));
            }
            return c.nomeados.get(nome);
        }
        if (!(qual instanceof Long || qual instanceof Integer)) {
            throw errado("o grupo é escolhido por número ou por nome", qual);
        }
        long k = ((Number) qual).longValue();
        int n = c.grupos.size();
        if (k < 0 || k > n) {
            throw new ErroDeIndice("a expressão tem " + n + " grupo" + (n == 1 ? "" : "s") + "; o grupo " + k + " não existe");
        }
        return k == 0 ? c.texto : c.grupos.get((int) k - 1);
    }

    public static List<String> correspondencia_grupos(Correspondencia c) {
        return new ArrayList<>(c.grupos);
    }

    public static Map<String, String> correspondencia_nomeados(Correspondencia c) {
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
                    default -> {
                        if (c < 0x20) {
                            s.append(String.format("\\u%04x", (int) c));
                        } else {
                            s.append(c);
                        }
                    }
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

    // ----- formatos: CSV, YAML e TOML, com as mesmas regras e mensagens do Gandr -----

    /** O valor como árvore de dados: nulo, lógico, inteiro, real, texto, lista e dicionário. */
    private static Object arvDe(Object v) {
        if (v == null || v instanceof Boolean || v instanceof Long || v instanceof String) {
            return v;
        }
        if (v instanceof Integer || v instanceof Short || v instanceof Byte) {
            return ((Number) v).longValue();
        }
        if (v instanceof BigInteger b) {
            return b.bitLength() < 64 ? (Object) b.longValue() : b.toString();
        }
        if (v instanceof Double || v instanceof Float) {
            double d = ((Number) v).doubleValue();
            return Double.isFinite(d) ? (Object) d : null;
        }
        if (v instanceof Character c) {
            return String.valueOf(c);
        }
        if (v instanceof Enum<?> e) {
            return e.name();
        }
        if (v instanceof Map<?, ?> m) {
            Map<String, Object> r = new LinkedHashMap<>();
            for (Map.Entry<?, ?> e : m.entrySet()) {
                Object k = e.getKey();
                r.put(k instanceof String s ? s : texto(k), arvDe(e.getValue()));
            }
            return r;
        }
        if (v instanceof Collection<?> || v instanceof Tupla) {
            Collection<?> c = v instanceof Tupla t ? tupla_paraVetor(t) : (Collection<?>) v;
            List<Object> r = new ArrayList<>(c.size());
            for (Object x : c) {
                r.add(arvDe(x));
            }
            return r;
        }
        if (v instanceof Object[] arr) {
            List<Object> r = new ArrayList<>(arr.length);
            for (Object x : arr) {
                r.add(arvDe(x));
            }
            return r;
        }
        if (v instanceof Record reg) {
            Map<String, Object> r = new LinkedHashMap<>();
            for (RecordComponent c : reg.getClass().getRecordComponents()) {
                Object x;
                try {
                    c.getAccessor().setAccessible(true);
                    x = c.getAccessor().invoke(reg);
                } catch (ReflectiveOperationException ex) {
                    x = null;
                }
                r.put(c.getName(), arvDe(x));
            }
            return r;
        }
        Map<String, Object> campos = camposDoObjeto(v);
        if (campos != null) {
            Map<String, Object> r = new LinkedHashMap<>();
            for (Map.Entry<String, Object> e : campos.entrySet()) {
                r.put(e.getKey(), arvDe(e.getValue()));
            }
            return r;
        }
        return texto(v);
    }

    private static Erro erroFormato(String formato, int linha, String msg) {
        return new Erro(formato + " mal formatado na linha " + linha + ": " + msg, null);
    }

    private static final java.util.regex.Pattern NUMERO_FMT =
        java.util.regex.Pattern.compile("[+-]?(\\d+\\.?\\d*|\\.\\d+)([eE][+-]?\\d+)?");

    /** Um número escrito em texto: inteiro sem ponto nem expoente, senão real finito; nulo se não for número. */
    private static Object numeroFmt(String s) {
        if (!NUMERO_FMT.matcher(s).matches()) {
            return null;
        }
        if (s.indexOf('.') < 0 && s.indexOf('e') < 0 && s.indexOf('E') < 0) {
            try {
                return Long.parseLong(s);
            } catch (NumberFormatException ex) {
                // grande demais para inteiro: vira real
            }
        }
        double d = Double.parseDouble(s);
        return Double.isFinite(d) ? (Object) d : null;
    }

    private static void textoJsonFmt(String t, StringBuilder s) {
        s.append('"');
        for (int k = 0; k < t.length(); k++) {
            char c = t.charAt(k);
            switch (c) {
                case '"' -> s.append("\\\"");
                case '\\' -> s.append("\\\\");
                case '\n' -> s.append("\\n");
                case '\t' -> s.append("\\t");
                case '\r' -> s.append("\\r");
                default -> {
                    if (c < 0x20) {
                        s.append(String.format("\\u%04x", (int) c));
                    } else {
                        s.append(c);
                    }
                }
            }
        }
        s.append('"');
    }

    private static String textoJsonFmt(String t) {
        StringBuilder s = new StringBuilder();
        textoJsonFmt(t, s);
        return s.toString();
    }

    private static String realTextoFmt(double r) {
        String s = texto(r);
        return s.indexOf('.') >= 0 || s.indexOf('e') >= 0 || s.indexOf('E') >= 0 ? s : s + ".0";
    }

    private static boolean espacoFmt(int c) {
        return LeitorJson.espaco(c);
    }

    private static String aparaInicio(String t) {
        int i = 0;
        while (i < t.length()) {
            int c = t.codePointAt(i);
            if (!espacoFmt(c)) {
                break;
            }
            i += Character.charCount(c);
        }
        return t.substring(i);
    }

    private static String aparaFim(String t) {
        int f = t.length();
        while (f > 0) {
            int c = t.codePointBefore(f);
            if (!espacoFmt(c)) {
                break;
            }
            f -= Character.charCount(c);
        }
        return t.substring(0, f);
    }

    private static String apara(String t) {
        return aparaInicio(aparaFim(t));
    }

    // ----- CSV -----

    private static String celulaCsv(Object a, String sep) {
        String s;
        if (a == null) {
            s = "";
        } else if (a instanceof Boolean b) {
            s = b ? "verdadeiro" : "falso";
        } else if (a instanceof Long n) {
            s = n.toString();
        } else if (a instanceof Double r) {
            s = texto((double) r);
        } else if (a instanceof String t) {
            s = t;
        } else {
            s = formatos_json(a);
        }
        if (s.contains(sep) || s.indexOf('"') >= 0 || s.indexOf('\n') >= 0 || s.indexOf('\r') >= 0
                || s.startsWith(" ") || s.endsWith(" ")) {
            return "\"" + s.replace("\"", "\"\"") + "\"";
        }
        return s;
    }

    private static String separadorFmt(Object[] a, int i) {
        Object x = argumento(a, i);
        if (x == null) {
            return ",";
        }
        if (x instanceof Character c) {
            return String.valueOf(c);
        }
        if (x instanceof String t && t.codePointCount(0, t.length()) == 1) {
            return t;
        }
        throw new ErroDeTipo("o separador precisa ser um único caractere, mas recebeu " + tipoDe(x));
    }

    private static boolean logicoOpcionalFmt(Object[] a, int i, boolean padrao) {
        return argumento(a, i) instanceof Boolean b ? b : padrao;
    }

    public static String formatos_csv(Object... a) {
        String sep = separadorFmt(a, 1);
        if (!(arvDe(argumento(a, 0)) instanceof List<?> linhas)) {
            throw new ErroDeTipo("csv recebe um vetor de linhas (vetores ou dicionários)");
        }
        StringBuilder s = new StringBuilder();
        if (!linhas.isEmpty() && linhas.get(0) instanceof Map<?, ?> primeira) {
            List<String> cab = new ArrayList<>();
            for (Object k : primeira.keySet()) {
                cab.add((String) k);
            }
            List<String> cels = new ArrayList<>();
            for (String k : cab) {
                cels.add(celulaCsv(k, sep));
            }
            s.append(String.join(sep, cels)).append('\n');
            for (int i = 0; i < linhas.size(); i++) {
                if (!(linhas.get(i) instanceof Map<?, ?> m)) {
                    throw new ErroDeTipo("a linha " + i + " não é um dicionário como a primeira");
                }
                cels.clear();
                for (String k : cab) {
                    cels.add(celulaCsv(m.get(k), sep));
                }
                s.append(String.join(sep, cels)).append('\n');
            }
        } else {
            for (int i = 0; i < linhas.size(); i++) {
                if (!(linhas.get(i) instanceof List<?> c)) {
                    throw new ErroDeTipo("a linha " + i + " não é um vetor");
                }
                List<String> cels = new ArrayList<>();
                for (Object x : c) {
                    cels.add(celulaCsv(x, sep));
                }
                s.append(String.join(sep, cels)).append('\n');
            }
        }
        return s.toString();
    }

    private static List<List<String>> lerCsvFmt(String t, String sep) {
        int sepC = sep.codePointAt(0);
        List<List<String>> linhas = new ArrayList<>();
        List<String> linha = new ArrayList<>();
        StringBuilder cel = new StringBuilder();
        boolean aspas = false;
        boolean alguma = false;
        int nLinha = 1;
        int i = 0;
        while (i < t.length()) {
            int c = t.codePointAt(i);
            i += Character.charCount(c);
            int prox = i < t.length() ? t.codePointAt(i) : -1;
            alguma = true;
            if (aspas) {
                if (c == '"' && prox == '"') {
                    i++;
                    cel.append('"');
                } else if (c == '"') {
                    aspas = false;
                } else {
                    if (c == '\n') {
                        nLinha++;
                    }
                    cel.appendCodePoint(c);
                }
                continue;
            }
            if (c == '"' && cel.length() == 0) {
                aspas = true;
            } else if (c == '\r' && prox == '\n') {
                // o \n que vem a seguir fecha a linha
            } else if (c == '\n' || c == '\r') {
                linha.add(cel.toString());
                cel.setLength(0);
                linhas.add(linha);
                linha = new ArrayList<>();
                nLinha++;
                alguma = false;
            } else if (c == sepC) {
                linha.add(cel.toString());
                cel.setLength(0);
            } else {
                cel.appendCodePoint(c);
            }
        }
        if (aspas) {
            throw erroFormato("CSV", nLinha, "aspas abertas e não fechadas");
        }
        if (alguma) {
            linha.add(cel.toString());
            linhas.add(linha);
        }
        return linhas;
    }

    private static Object celulaLidaFmt(String s, boolean converter) {
        if (converter) {
            Object n = numeroFmt(apara(s));
            if (n != null) {
                return n;
            }
        }
        return s;
    }

    public static Object formatos_lerCsv(Object... a) {
        String t = textoArg(argumento(a, 0));
        String sep = separadorFmt(a, 1);
        boolean cabecalho = logicoOpcionalFmt(a, 2, false);
        boolean converter = logicoOpcionalFmt(a, 3, false);
        List<List<String>> linhas = lerCsvFmt(t, sep);
        List<Object> r = new ArrayList<>();
        if (!cabecalho) {
            for (List<String> l : linhas) {
                List<Object> v = new ArrayList<>(l.size());
                for (String c : l) {
                    v.add(celulaLidaFmt(c, converter));
                }
                r.add(v);
            }
            return r;
        }
        if (linhas.isEmpty()) {
            return r;
        }
        List<String> cab = linhas.get(0);
        for (int n = 1; n < linhas.size(); n++) {
            List<String> l = linhas.get(n);
            if (l.size() != cab.size()) {
                throw erroFormato("CSV", n + 1,
                    "a linha tem " + l.size() + " colunas, mas o cabeçalho tem " + cab.size());
            }
            Map<String, Object> d = new LinkedHashMap<>();
            for (int k = 0; k < cab.size(); k++) {
                d.put(cab.get(k), celulaLidaFmt(l.get(k), converter));
            }
            r.add(d);
        }
        return r;
    }

    // ----- YAML -----

    private static boolean precisaAspasYaml(String t) {
        if (t.isEmpty() || !apara(t).equals(t) || t.contains(": ") || t.contains(" #") || t.endsWith(":")
                || t.contains("\n")) {
            return true;
        }
        if ("-[]{}#&*!|>'\"%@`?,".indexOf(t.charAt(0)) >= 0) {
            return true;
        }
        return !(escalarYaml(t) instanceof String);
    }

    private static String escalarTextoYaml(Object a) {
        if (a == null) {
            return "null";
        }
        if (a instanceof Boolean b) {
            return b ? "true" : "false";
        }
        if (a instanceof Double r) {
            return realTextoFmt(r);
        }
        if (a instanceof String t) {
            return precisaAspasYaml(t) ? textoJsonFmt(t) : t;
        }
        return a.toString();
    }

    private static void escreverYaml(Object a, int nivel, StringBuilder s) {
        String ind = "  ".repeat(nivel);
        if (a instanceof List<?> l && l.isEmpty()) {
            s.append(" []\n");
        } else if (a instanceof Map<?, ?> m && m.isEmpty()) {
            s.append(" {}\n");
        } else if (a instanceof List<?> l) {
            if (s.length() > 0 && s.charAt(s.length() - 1) != '\n') {
                s.append('\n');
            }
            for (Object x : l) {
                s.append(ind).append('-');
                if (x instanceof Map<?, ?> m && !m.isEmpty()) {
                    StringBuilder sub = new StringBuilder();
                    escreverYaml(x, nivel + 1, sub);
                    s.append(' ').append(aparaInicio(sub.toString()));
                } else {
                    escreverYaml(x, nivel + 1, s);
                }
            }
        } else if (a instanceof Map<?, ?> m) {
            if (s.length() > 0 && s.charAt(s.length() - 1) != '\n') {
                s.append('\n');
            }
            for (Map.Entry<?, ?> e : m.entrySet()) {
                s.append(ind).append(escalarTextoYaml(e.getKey())).append(':');
                escreverYaml(e.getValue(), nivel + 1, s);
            }
        } else {
            s.append(' ').append(escalarTextoYaml(a)).append('\n');
        }
    }

    public static String formatos_yaml(Object... a) {
        StringBuilder s = new StringBuilder();
        escreverYaml(arvDe(argumento(a, 0)), 0, s);
        return aparaInicio(s.toString());
    }

    private static Object escalarYaml(String t0) {
        String t = apara(t0);
        switch (t) {
            case "", "~", "null", "Null", "NULL", "nulo" -> {
                return null;
            }
            case "true", "True", "TRUE", "verdadeiro", "sim" -> {
                return true;
            }
            case "false", "False", "FALSE", "falso", "não" -> {
                return false;
            }
            default -> {
            }
        }
        if (t.length() >= 2 && t.startsWith("\"") && t.endsWith("\"")) {
            try {
                if (formatos_lerJson(t) instanceof String s) {
                    return s;
                }
            } catch (Erro ex) {
                // não é um texto JSON válido: segue como texto cru
            }
        }
        if (t.length() >= 2 && t.startsWith("'") && t.endsWith("'")) {
            return t.substring(1, t.length() - 1).replace("''", "'");
        }
        if (!t.startsWith("_")) {
            Object n = numeroFmt(t.replace("_", ""));
            if (n != null) {
                return n;
            }
        }
        return t;
    }

    private static String semComentarioYaml(String l) {
        int aspas = 0;
        int ant = ' ';
        int i = 0;
        while (i < l.length()) {
            int c = l.codePointAt(i);
            if (aspas != 0) {
                if (c == aspas) {
                    aspas = 0;
                }
            } else if (c == '"' || c == '\'') {
                aspas = c;
            } else if (c == '#' && (i == 0 || espacoFmt(ant))) {
                return l.substring(0, i);
            }
            ant = c;
            i += Character.charCount(c);
        }
        return l;
    }

    /** `chave: valor` da linha; nulo se a linha não for um par. */
    private static String[] chaveValorYaml(String t) {
        if (t.startsWith("\"") || t.startsWith("'")) {
            char q = t.charAt(0);
            int fim = t.indexOf(q, 1);
            if (fim < 0) {
                return null;
            }
            String resto = aparaInicio(t.substring(fim + 1));
            if (!resto.startsWith(":")) {
                return null;
            }
            if (!(escalarYaml(t.substring(0, fim + 1)) instanceof String k)) {
                return null;
            }
            return new String[] {k, resto.substring(1)};
        }
        int i = t.indexOf(": ");
        if (i < 0) {
            if (!t.endsWith(":")) {
                return null;
            }
            i = t.length() - 1;
        }
        return new String[] {apara(t.substring(0, i)), t.substring(i + 1)};
    }

    private static boolean itemYaml(String t) {
        return t.equals("-") || t.startsWith("- ");
    }

    private static List<String> dividirFluxoYaml(String t) {
        List<String> partes = new ArrayList<>();
        StringBuilder atual = new StringBuilder();
        int aspas = 0;
        int i = 0;
        while (i < t.length()) {
            int c = t.codePointAt(i);
            i += Character.charCount(c);
            if (aspas != 0) {
                if (c == aspas) {
                    aspas = 0;
                }
                atual.appendCodePoint(c);
            } else if (c == '"' || c == '\'') {
                aspas = c;
                atual.appendCodePoint(c);
            } else if (c == ',') {
                partes.add(atual.toString());
                atual.setLength(0);
            } else {
                atual.appendCodePoint(c);
            }
        }
        partes.add(atual.toString());
        return partes;
    }

    private record LinhaYaml(int n, int recuo, String t) {
    }

    private static final class LeitorYaml {
        final List<LinhaYaml> linhas;
        int i;

        LeitorYaml(List<LinhaYaml> linhas) {
            this.linhas = linhas;
        }

        Erro erro(String msg) {
            int n = i < linhas.size() ? linhas.get(i).n() : linhas.isEmpty() ? 1 : linhas.get(linhas.size() - 1).n();
            return erroFormato("YAML", n, msg);
        }

        Object bloco(int recuo) {
            if (i >= linhas.size()) {
                return null;
            }
            LinhaYaml l = linhas.get(i);
            if (l.recuo() < recuo) {
                return null;
            }
            if (itemYaml(l.t())) {
                return lista(l.recuo());
            }
            if (chaveValorYaml(l.t()) != null) {
                return mapa(l.recuo());
            }
            i++;
            return fluxo(l.t());
        }

        Object fluxo(String t0) {
            String t = apara(t0);
            if (t.startsWith("[") || t.startsWith("{")) {
                try {
                    return formatos_lerJson(t);
                } catch (Erro ex) {
                    // segue com as regras do YAML em linha
                }
                String dentro = t.length() >= 2 ? t.substring(1, t.length() - 1) : "";
                if (t.startsWith("[") && t.endsWith("]")) {
                    List<Object> l = new ArrayList<>();
                    for (String x : dividirFluxoYaml(dentro)) {
                        if (!apara(x).isEmpty()) {
                            l.add(escalarYaml(x));
                        }
                    }
                    return l;
                }
                if (t.endsWith("}")) {
                    Map<String, Object> m = new LinkedHashMap<>();
                    for (String p : dividirFluxoYaml(dentro)) {
                        if (apara(p).isEmpty()) {
                            continue;
                        }
                        int dp = p.indexOf(':');
                        if (dp < 0) {
                            throw erro("esperava `chave: valor` em " + aspas(p));
                        }
                        String k = apara(p.substring(0, dp));
                        int a = 0;
                        int b = k.length();
                        while (a < b && k.charAt(a) == '"') {
                            a++;
                        }
                        while (b > a && k.charAt(b - 1) == '"') {
                            b--;
                        }
                        m.put(k.substring(a, b), escalarYaml(p.substring(dp + 1)));
                    }
                    return m;
                }
                throw erro("colchete ou chave sem fechamento");
            }
            return escalarYaml(t);
        }

        Object lista(int recuo) {
            List<Object> l = new ArrayList<>();
            while (i < linhas.size()) {
                LinhaYaml li = linhas.get(i);
                if (li.recuo() < recuo) {
                    break;
                }
                if (li.recuo() > recuo) {
                    throw erro("recuo inesperado");
                }
                if (!itemYaml(li.t())) {
                    break;
                }
                String resto = aparaInicio(li.t().substring(1));
                if (resto.isEmpty()) {
                    i++;
                    l.add(bloco(recuo + 1));
                } else {
                    int novo = li.recuo() + (li.t().length() - resto.length());
                    linhas.set(i, new LinhaYaml(li.n(), novo, resto));
                    l.add(bloco(novo));
                }
            }
            return l;
        }

        Object mapa(int recuo) {
            Map<String, Object> m = new LinkedHashMap<>();
            while (i < linhas.size()) {
                LinhaYaml li = linhas.get(i);
                if (li.recuo() < recuo) {
                    break;
                }
                if (li.recuo() > recuo) {
                    throw erro("recuo inesperado");
                }
                String[] kv = chaveValorYaml(li.t());
                if (kv == null) {
                    throw erro("esperava `chave: valor`, mas achou " + aspas(li.t()));
                }
                i++;
                String v = apara(kv[1]);
                Object x;
                if (v.isEmpty()) {
                    if (i < linhas.size()) {
                        LinhaYaml prox = linhas.get(i);
                        if (prox.recuo() > recuo || (prox.recuo() == recuo && itemYaml(prox.t()))) {
                            x = bloco(prox.recuo());
                        } else {
                            x = null;
                        }
                    } else {
                        x = null;
                    }
                } else if (v.equals("|") || v.equals(">")) {
                    x = textoEmBloco(recuo, v.equals(">"));
                } else {
                    x = fluxo(v);
                }
                m.put(kv[0], x);
            }
            return m;
        }

        String textoEmBloco(int recuo, boolean dobrar) {
            List<String> partes = new ArrayList<>();
            while (i < linhas.size() && linhas.get(i).recuo() > recuo) {
                partes.add(linhas.get(i).t());
                i++;
            }
            return String.join(dobrar ? " " : "\n", partes) + "\n";
        }
    }

    /** As linhas como `str::lines` do Rust: sem a última vazia e sem o \r do fim. */
    private static List<String> linhasFmt(String t) {
        List<String> r = new ArrayList<>();
        int ini = 0;
        while (ini < t.length()) {
            int fim = t.indexOf('\n', ini);
            String l = fim < 0 ? t.substring(ini) : t.substring(ini, fim);
            if (l.endsWith("\r")) {
                l = l.substring(0, l.length() - 1);
            }
            r.add(l);
            if (fim < 0) {
                break;
            }
            ini = fim + 1;
        }
        return r;
    }

    public static Object formatos_lerYaml(Object... a) {
        String t = textoArg(argumento(a, 0));
        List<LinhaYaml> linhas = new ArrayList<>();
        List<String> ls = linhasFmt(t);
        for (int n = 0; n < ls.size(); n++) {
            String l = ls.get(n);
            String ap = apara(l);
            if (ap.equals("---") || ap.equals("...")) {
                continue;
            }
            if (l.startsWith("\t")) {
                throw erroFormato("YAML", n + 1, "o recuo em YAML usa espaços, não tabulação");
            }
            String sem = aparaFim(semComentarioYaml(l));
            if (apara(sem).isEmpty()) {
                continue;
            }
            String semInicio = aparaInicio(sem);
            linhas.add(new LinhaYaml(n + 1, sem.length() - semInicio.length(), semInicio));
        }
        LeitorYaml l = new LeitorYaml(linhas);
        Object r = l.bloco(0);
        if (l.i < l.linhas.size()) {
            throw l.erro("conteúdo fora do lugar (confira o recuo)");
        }
        return r;
    }

    // ----- TOML -----

    /** Falha da montagem das tabelas do TOML; vira erro com a linha atual. */
    private static final class FalhaToml extends RuntimeException {
        FalhaToml(String msg) {
            super(msg, null, false, false);
        }
    }

    private static String chaveToml(String k) {
        boolean crua = !k.isEmpty();
        for (int i = 0; i < k.length() && crua; i++) {
            char c = k.charAt(i);
            crua = (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_' || c == '-';
        }
        return crua ? k : textoJsonFmt(k);
    }

    private static String valorTomlEmLinha(Object a) {
        if (a == null) {
            throw new FalhaToml("TOML não tem valor nulo");
        }
        if (a instanceof Boolean b) {
            return b ? "true" : "false";
        }
        if (a instanceof Long n) {
            return n.toString();
        }
        if (a instanceof Double r) {
            return realTextoFmt(r);
        }
        if (a instanceof String t) {
            return textoJsonFmt(t);
        }
        if (a instanceof List<?> l) {
            List<String> itens = new ArrayList<>();
            for (Object x : l) {
                itens.add(valorTomlEmLinha(x));
            }
            return "[" + String.join(", ", itens) + "]";
        }
        Map<?, ?> m = (Map<?, ?>) a;
        List<String> itens = new ArrayList<>();
        for (Map.Entry<?, ?> e : m.entrySet()) {
            if (e.getValue() != null) {
                itens.add(chaveToml((String) e.getKey()) + " = " + valorTomlEmLinha(e.getValue()));
            }
        }
        return "{ " + String.join(", ", itens) + " }";
    }

    private static boolean tabelaDeTabelasToml(Object a) {
        if (!(a instanceof List<?> l) || l.isEmpty()) {
            return false;
        }
        for (Object x : l) {
            if (!(x instanceof Map)) {
                return false;
            }
        }
        return true;
    }

    private static void escreverToml(Map<?, ?> m, String caminho, StringBuilder s) {
        for (Map.Entry<?, ?> e : m.entrySet()) {
            Object x = e.getValue();
            if (x == null || x instanceof Map || tabelaDeTabelasToml(x)) {
                continue;
            }
            s.append(chaveToml((String) e.getKey())).append(" = ").append(valorTomlEmLinha(x)).append('\n');
        }
        for (Map.Entry<?, ?> e : m.entrySet()) {
            String k = chaveToml((String) e.getKey());
            String nome = caminho.isEmpty() ? k : caminho + "." + k;
            Object x = e.getValue();
            if (x instanceof Map<?, ?> sub) {
                if (s.length() > 0) {
                    s.append('\n');
                }
                s.append('[').append(nome).append("]\n");
                escreverToml(sub, nome, s);
            } else if (tabelaDeTabelasToml(x)) {
                for (Object t : (List<?>) x) {
                    if (s.length() > 0) {
                        s.append('\n');
                    }
                    s.append("[[").append(nome).append("]]\n");
                    escreverToml((Map<?, ?>) t, nome, s);
                }
            }
        }
    }

    public static String formatos_toml(Object... a) {
        if (!(arvDe(argumento(a, 0)) instanceof Map<?, ?> m)) {
            throw new ErroDeTipo("toml recebe um dicionário (ou registro) com as chaves do topo");
        }
        StringBuilder s = new StringBuilder();
        try {
            escreverToml(m, "", s);
        } catch (FalhaToml f) {
            throw new ErroAritmetico(f.getMessage());
        }
        return s.toString();
    }

    @SuppressWarnings("unchecked")
    private static void inserirToml(Map<String, Object> m, List<String> k, int de, Object v) {
        String primeira = k.get(de);
        if (de == k.size() - 1) {
            if (m.containsKey(primeira)) {
                throw new FalhaToml("a chave `" + primeira + "` aparece duas vezes");
            }
            m.put(primeira, v);
            return;
        }
        Object alvo = m.computeIfAbsent(primeira, x -> new LinkedHashMap<String, Object>());
        if (alvo instanceof Map<?, ?> sub) {
            inserirToml((Map<String, Object>) sub, k, de + 1, v);
        } else if (alvo instanceof List<?> l) {
            if (!l.isEmpty() && l.get(l.size() - 1) instanceof Map<?, ?> sub) {
                inserirToml((Map<String, Object>) sub, k, de + 1, v);
            } else {
                throw new FalhaToml("`" + primeira + "` não é uma tabela");
            }
        } else {
            throw new FalhaToml("`" + primeira + "` já tem um valor e não pode virar tabela");
        }
    }

    @SuppressWarnings("unchecked")
    private static Map<String, Object> tabelaToml(Map<String, Object> m, List<String> k, int de, boolean novaDaLista) {
        String primeira = k.get(de);
        boolean ultima = de == k.size() - 1;
        Object alvo = m.get(primeira);
        if (alvo == null && !m.containsKey(primeira)) {
            alvo = ultima && novaDaLista ? new ArrayList<Object>() : new LinkedHashMap<String, Object>();
            m.put(primeira, alvo);
        }
        if (ultima && novaDaLista) {
            if (!(alvo instanceof List<?> l)) {
                throw new FalhaToml("`" + primeira + "` já existe e não é uma lista de tabelas");
            }
            Map<String, Object> t = new LinkedHashMap<>();
            ((List<Object>) l).add(t);
            return t;
        }
        Map<String, Object> sub;
        if (alvo instanceof Map<?, ?> mm) {
            sub = (Map<String, Object>) mm;
        } else if (alvo instanceof List<?> l) {
            if (!l.isEmpty() && l.get(l.size() - 1) instanceof Map<?, ?> mm) {
                sub = (Map<String, Object>) mm;
            } else {
                throw new FalhaToml("`" + primeira + "` não é uma tabela");
            }
        } else {
            throw new FalhaToml("`" + primeira + "` já tem um valor e não pode virar tabela");
        }
        return ultima ? sub : tabelaToml(sub, k, de + 1, novaDaLista);
    }

    private static final class LeitorToml {
        final int[] c;
        int i;
        int linha = 1;

        LeitorToml(String t) {
            c = t.codePoints().toArray();
        }

        int em(int k) {
            return k < c.length ? c[k] : -1;
        }

        Erro erro(String msg) {
            return erroFormato("TOML", linha, msg);
        }

        void espacos(boolean quebras) {
            while (i < c.length) {
                int x = c[i];
                if (x == ' ' || x == '\t' || x == '\r') {
                    i++;
                } else if (x == '\n' && quebras) {
                    i++;
                    linha++;
                } else if (x == '#') {
                    while (i < c.length && c[i] != '\n') {
                        i++;
                    }
                } else {
                    break;
                }
            }
        }

        static boolean letraDeChave(int x) {
            if (Character.isAlphabetic(x)) {
                return true;
            }
            int tipo = Character.getType(x);
            return tipo == Character.DECIMAL_DIGIT_NUMBER || tipo == Character.LETTER_NUMBER
                || tipo == Character.OTHER_NUMBER || x == '_' || x == '-';
        }

        String trecho(int de, int ate) {
            return new String(c, de, ate - de);
        }

        List<String> chave() {
            List<String> partes = new ArrayList<>();
            while (true) {
                espacos(false);
                int x = em(i);
                if (x == '"') {
                    partes.add(texto());
                } else if (x == '\'') {
                    partes.add(textoLiteral());
                } else {
                    int ini = i;
                    while (i < c.length && letraDeChave(c[i])) {
                        i++;
                    }
                    if (ini == i) {
                        throw erro("esperava o nome de uma chave");
                    }
                    partes.add(trecho(ini, i));
                }
                espacos(false);
                if (em(i) == '.') {
                    i++;
                } else {
                    return partes;
                }
            }
        }

        String texto() {
            int ini = i;
            i++;
            while (i < c.length) {
                int x = c[i];
                if (x == '\\') {
                    i += 2;
                } else if (x == '"') {
                    break;
                } else if (x == '\n') {
                    throw erro("texto sem as aspas de fechamento");
                } else {
                    i++;
                }
            }
            if (i >= c.length) {
                throw erro("texto sem as aspas de fechamento");
            }
            i++;
            try {
                if (formatos_lerJson(trecho(ini, i)) instanceof String s) {
                    return s;
                }
            } catch (Erro ex) {
                // cai no erro abaixo
            }
            throw erro("escape inválido dentro do texto");
        }

        String textoLiteral() {
            i++;
            int ini = i;
            while (i < c.length && c[i] != '\'' && c[i] != '\n') {
                i++;
            }
            if (em(i) != '\'') {
                throw erro("texto sem o apóstrofo de fechamento");
            }
            String s = trecho(ini, i);
            i++;
            return s;
        }

        Object valor() {
            espacos(false);
            int x = em(i);
            if (x == '"') {
                if (em(i + 1) == '"' && em(i + 2) == '"') {
                    i += 3;
                    if (em(i) == '\n') {
                        i++;
                        linha++;
                    }
                    int ini = i;
                    while (i + 2 < c.length && !(c[i] == '"' && c[i + 1] == '"' && c[i + 2] == '"')) {
                        if (c[i] == '\n') {
                            linha++;
                        }
                        i++;
                    }
                    if (i + 2 >= c.length) {
                        throw erro("texto de várias linhas sem as aspas triplas de fechamento");
                    }
                    String s = trecho(ini, i);
                    i += 3;
                    return s;
                }
                return texto();
            }
            if (x == '\'') {
                return textoLiteral();
            }
            if (x == '[') {
                i++;
                List<Object> l = new ArrayList<>();
                while (true) {
                    espacos(true);
                    if (em(i) == ']') {
                        i++;
                        return l;
                    }
                    l.add(valor());
                    espacos(true);
                    int y = em(i);
                    if (y == ',') {
                        i++;
                    } else if (y != ']') {
                        throw erro("esperava ',' ou ']' na lista");
                    }
                }
            }
            if (x == '{') {
                i++;
                Map<String, Object> m = new LinkedHashMap<>();
                while (true) {
                    espacos(false);
                    if (em(i) == '}') {
                        i++;
                        return m;
                    }
                    List<String> k = chave();
                    espacos(false);
                    if (em(i) != '=') {
                        throw erro("esperava '=' depois da chave");
                    }
                    i++;
                    Object v = valor();
                    try {
                        inserirToml(m, k, 0, v);
                    } catch (FalhaToml f) {
                        throw erro(f.getMessage());
                    }
                    espacos(false);
                    int y = em(i);
                    if (y == ',') {
                        i++;
                    } else if (y != '}') {
                        throw erro("esperava ',' ou '}' na tabela em linha");
                    }
                }
            }
            if (x < 0) {
                throw erro("faltou o valor depois do '='");
            }
            int ini = i;
            while (i < c.length && ",]}\n#\r".indexOf(c[i]) < 0) {
                i++;
            }
            String t = apara(trecho(ini, i));
            switch (t) {
                case "true" -> {
                    return true;
                }
                case "false" -> {
                    return false;
                }
                case "inf", "+inf", "-inf", "nan" -> throw erro("infinito e NaN não são aceitos");
                default -> {
                }
            }
            Object n = numeroFmt(t.replace("_", ""));
            if (n != null) {
                return n;
            }
            byte[] b = t.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            if (b.length >= 10 && b[4] == '-') {
                return t;
            }
            throw erro("valor desconhecido: " + aspas(t) + " (textos ficam entre aspas)");
        }
    }

    public static Object formatos_lerToml(Object... a) {
        LeitorToml l = new LeitorToml(textoArg(argumento(a, 0)));
        Map<String, Object> raiz = new LinkedHashMap<>();
        List<String> atual = new ArrayList<>();
        while (true) {
            l.espacos(true);
            if (l.i >= l.c.length) {
                break;
            }
            if (l.c[l.i] == '[') {
                l.i++;
                boolean dupla = l.em(l.i) == '[';
                if (dupla) {
                    l.i++;
                }
                List<String> k = l.chave();
                String fecha = dupla ? "]]" : "]";
                for (int q = 0; q < fecha.length(); q++) {
                    if (l.em(l.i) != fecha.charAt(q)) {
                        throw l.erro("esperava '" + fecha + "' fechando o nome da tabela");
                    }
                    l.i++;
                }
                try {
                    tabelaToml(raiz, k, 0, dupla);
                } catch (FalhaToml f) {
                    throw l.erro(f.getMessage());
                }
                atual = k;
            } else {
                List<String> k = l.chave();
                l.espacos(false);
                if (l.em(l.i) != '=') {
                    throw l.erro("esperava '=' depois da chave");
                }
                l.i++;
                Object v = l.valor();
                try {
                    Map<String, Object> destino = atual.isEmpty() ? raiz : tabelaToml(raiz, atual, 0, false);
                    inserirToml(destino, k, 0, v);
                } catch (FalhaToml f) {
                    throw l.erro(f.getMessage());
                }
            }
            l.espacos(false);
            if (l.i >= l.c.length) {
                break;
            }
            if (l.c[l.i] != '\n') {
                throw l.erro("sobrou texto na linha: '" + new String(Character.toChars(l.c[l.i])) + "'");
            }
        }
        return raiz;
    }

    public static String formatos_milhares(long n) {
        return (n < 0 ? "-" : "") + milhares(Long.toString(n).replace("-", ""));
    }

    /** Os algarismos de um número sem sinal, de três em três: 1234567 é 1.234.567. */
    private static String milhares(String s) {
        StringBuilder r = new StringBuilder();
        for (int i = 0; i < s.length(); i++) {
            if (i > 0 && (s.length() - i) % 3 == 0) {
                r.append('.');
            }
            r.append(s.charAt(i));
        }
        return r.toString();
    }

    /** O número como se escreve no Brasil: 1234.5 com duas casas é 1.234,50. */
    private static String reaisBr(double x, int casas) {
        if (!Double.isFinite(x)) {
            return texto(x);
        }
        String s = casasFixas(Math.abs(x), casas);
        int ponto = s.indexOf('.');
        String r = ponto < 0 ? milhares(s) : milhares(s.substring(0, ponto)) + "," + s.substring(ponto + 1);
        return x < 0 && r.matches(".*[1-9].*") ? "-" + r : r;
    }

    public static String formatos_moeda(double v) {
        return "R$ " + reaisBr(v, 2);
    }

    public static String formatos_porcentagem(double v) {
        return formatos_porcentagem(v, null);
    }

    public static String formatos_porcentagem(double v, Long casas) {
        double x = v * 100.0;
        String s = casas == null ? texto(x).replace('.', ',') : reaisBr(x, (int) Math.max(0, Math.min(15, casas)));
        return (s.endsWith(",0") ? s.substring(0, s.length() - 2) : s) + "%";
    }

    // ----- valores do tipo `qualquer` ---------------------------------------------

    private static String nomeDoMembro(String n) {
        return n.endsWith("_") ? n.substring(0, n.length() - 1) : n;
    }

    /** A classe do objeto; para uma classe guardada num valor, ela mesma. */
    private static Class<?> classeDe(Object alvo) {
        return alvo instanceof Class<?> c ? c : alvo.getClass();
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
            throw new Erro("`" + n + "` é privado em `" + nomeDe(dona) + "`");
        }
        if (java.lang.reflect.Modifier.isProtected(mods) && (quem == null || !dona.isAssignableFrom(quem))) {
            throw new Erro("`" + n + "` é protegido em `" + nomeDe(dona) + "`");
        }
    }

    private static RuntimeException semMembro(Object alvo, String nome) {
        if (alvo instanceof Nativo n) {
            return new ErroDeTipo(n.tipoGandr() + " não tem o método `" + nomeDoMembro(nome) + "`");
        }
        String dono = alvo instanceof Class<?> c ? "a classe " + nomeDe(c) : tipoDe(alvo);
        return new Erro(dono + " não tem o membro `" + nomeDoMembro(nome) + "`");
    }

    /** `alvo.nome` quando `alvo` é do tipo `qualquer`: confere `privado` e `protegido` na execução. */
    public static Object campo(Object alvo, String nome, Class<?> quem) {
        if (alvo == null) throw new ErroDeNulo("o valor é nulo; não dá para ler `" + nomeDoMembro(nome) + "`");
        if (alvo instanceof Map<?, ?> m && m.containsKey(nome)) return m.get(nome);
        java.lang.reflect.Field f = campoDaClasse(classeDe(alvo), nome);
        try {
            if (f != null) {
                // o Java guarda os campos de um registro como privados
                if (!f.getDeclaringClass().isRecord()) {
                    conferirAcesso(f.getModifiers(), f.getDeclaringClass(), quem, nome);
                }
                f.setAccessible(true);
                return f.get(alvo);
            }
            String cap = Character.toUpperCase(nome.charAt(0)) + nome.substring(1);
            for (String m : new String[] {nome, "get" + cap}) {
                java.lang.reflect.Method mt = metodoSemArgumentos(classeDe(alvo), m);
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
        String semAcento = texto_semAcentos(nome);
        if (!semAcento.equals(nome)) return campo(alvo, semAcento, quem);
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
        java.lang.reflect.Field f = campoDaClasse(classeDe(alvo), nome);
        try {
            if (f != null) {
                if (f.getDeclaringClass().isRecord()) {
                    throw new ErroDeTipo("os campos de um registro não mudam (`" + nomeDoMembro(nome) + "`)");
                }
                conferirAcesso(f.getModifiers(), f.getDeclaringClass(), quem, nome);
                f.setAccessible(true);
                f.set(alvo, converterPara(f.getType(), valor));
                return;
            }
            String cap = Character.toUpperCase(nome.charAt(0)) + nome.substring(1);
            for (Class<?> k = classeDe(alvo); k != null && k != Object.class; k = k.getSuperclass()) {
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
        if (alvo == null) throw new ErroDeNulo("o valor é nulo; não dá para chamar `" + nomeDoMembro(nome) + "`");
        java.lang.reflect.Method achado = null;
        for (Class<?> k = classeDe(alvo); k != null && achado == null; k = k.getSuperclass()) {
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
            for (Method m : alvo.getClass().getMethods()) {
                if (!m.getName().equals(nome)) continue;
                String tipos = Arrays.stream(args).map(Gandr::nomeTipo).collect(Collectors.joining(", "));
                throw new ErroDeTipo("`" + nomeDoMembro(nome) + "` não aceita (" + tipos + ")");
            }
            throw new ErroDeTipo(nomeTipo(alvo) + " não tem o método `" + nomeDoMembro(nome) + "`");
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
        if (alvo == null) throw new ErroDeNulo("o valor é nulo; não dá para chamar `" + nome + "`");
        Object[] todos = new Object[args.length + 1];
        todos[0] = alvo;
        System.arraycopy(args, 0, todos, 1, args.length);
        Method m = doApoio(texto_semAcentos(tipoDe(alvo)) + "_" + texto_semAcentos(nome), todos);
        // um objeto de classe: o método dele mesmo
        return m == null ? chamar(alvo, nome, Gandr.class, args) : invocar(m, todos);
    }

    /** Uma função da biblioteca guardada num valor sem tipo no programa (`var f = somar`). */
    public static FuncaoLivre nativa(String nome) {
        return args -> {
            Method m = doApoio(nome.equals("escreva") ? "escrevaTudo" : nome, args);
            if (m == null) {
                throw new ErroDeTipo("`" + nome + "` não aceita " + args.length + " argumento(s) desses tipos");
            }
            return invocar(m, args);
        };
    }

    /** O mesmo, para um lugar que já diz os tipos (`linhas.mapear(somar)` com linhas de reais). */
    @SuppressWarnings("unchecked")
    public static <A, R> Function<A, R> nativa1(String nome) {
        FuncaoLivre f = nativa(nome);
        return x -> (R) f.chamar(x);
    }

    public static void escrevaTudo(Object... v) {
        System.out.println(Arrays.stream(v).map(Gandr::texto).collect(Collectors.joining(" ")));
    }

    private static Map<String, List<Method>> apoio;

    /** A função do apoio com este nome que aceita os argumentos. Uma que recebe `Object` tem a vez. */
    private static Method doApoio(String nome, Object[] args) {
        if (apoio == null) {
            Map<String, List<Method>> m = new HashMap<>();
            for (Method f : Gandr.class.getMethods()) {
                if (java.lang.reflect.Modifier.isStatic(f.getModifiers())) {
                    m.computeIfAbsent(f.getName(), k -> new ArrayList<>()).add(f);
                }
            }
            for (List<Method> l : m.values()) {
                l.sort(Comparator.comparing((Method f) -> f.isVarArgs())
                        .thenComparing(f -> f.getParameterCount() > 0 && f.getParameterTypes()[0] != Object.class)
                        .thenComparing(f -> f.toString()));
            }
            apoio = m;
        }
        for (Method f : apoio.getOrDefault(nome, List.of())) {
            if (aceita(f.getParameterTypes(), f.isVarArgs(), args)) return f;
        }
        return null;
    }

    private static Object invocar(Method m, Object[] args) {
        try {
            return m.invoke(null, ajustar(m.getParameterTypes(), m.isVarArgs(), args));
        } catch (IllegalAccessException e) {
            throw new Erro(e.getMessage());
        } catch (java.lang.reflect.InvocationTargetException e) {
            throw relancar(e);
        }
    }

    /** Chama um valor de função guardado num `qualquer`. */
    @SuppressWarnings("unchecked")
    public static Object chamarValor(Object f, Object... args) {
        if (f == null) throw new ErroDeNulo("chamada de um valor nulo");
        if (f instanceof Class<?> c) return criar(c, args);
        if (f instanceof FuncaoLivre g) return g.chamar(args);
        if (temOperador(f, "chamar", args.length)) return chamar(f, "chamar", Gandr.class, args);
        if (!ehFuncao(f)) throw new ErroDeTipo(nomeTipo(f) + " não é uma função");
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
        // as interfaces de função do apoio não são públicas, então os métodos vêm delas
        List<java.lang.reflect.Method> metodos = new ArrayList<>();
        for (Class<?> i : f.getClass().getInterfaces()) metodos.addAll(List.of(i.getDeclaredMethods()));
        metodos.addAll(List.of(f.getClass().getMethods()));
        for (java.lang.reflect.Method m : metodos) {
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
        throw new ErroDeTipo("a função não aceita " + args.length + " argumento(s) desses tipos");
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
        return p.isInstance(a) || (p == Double.class && a instanceof Long) || outraForma(p, a) != null;
    }

    /**
     * A função `f` na forma que o apoio pede: `v.paraCada(x => x * 2)` com `v` sem tipo traz uma
     * função que devolve um valor, e `v.mapear(somar)` traz uma da biblioteca. Nulo se não serve.
     */
    private static Object outraForma(Class<?> p, Object f) {
        boolean livre = f instanceof FuncaoLivre;
        if (p == Consumer.class && (livre || f instanceof Function<?, ?>)) return (Consumer<Object>) x -> chamarValor(f, x);
        if (p == Function.class && (livre || f instanceof Consumer<?>)) return (Function<Object, Object>) x -> chamarValor(f, x);
        if (p == BiFunction.class && livre) return (BiFunction<Object, Object, Object>) (x, y) -> chamarValor(f, x, y);
        if (p == Supplier.class && livre) return (Supplier<Object>) () -> chamarValor(f);
        return null;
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
        Object f = p.isInstance(v) ? null : outraForma(p, v);
        return f == null ? v : f;
    }

    /** Um `qualquer` usado onde se espera um real. */
    public static double comoReal(Object v) {
        if (v instanceof Number n) return n.doubleValue();
        throw errado("esperava número", v);
    }

    /** O inteiro vira real; o nulo e os outros valores ficam como estão. */
    public static Double realOuNulo(Object v) {
        if (v instanceof Long || v instanceof Integer) return ((Number) v).doubleValue();
        if (v == null || v instanceof Double) return (Double) v;
        throw errado("esperava número", v);
    }

    /** O valor passado pela conversão, calculado uma vez só. */
    public static <T, R> R converter(T v, Function<? super T, ? extends R> f) {
        return f.apply(v);
    }

    /** Os argumentos de `de` em diante, para o parâmetro variádico de uma função. */
    public static <T> List<T> resto(Object[] a, int de, Function<Object, ? extends T> f) {
        List<T> r = new ArrayList<>();
        for (int i = de; i < a.length; i++) r.add(f.apply(a[i]));
        return r;
    }

    /** Um objeto da classe guardada num valor (`var c = Ponto; c(1, 2)`). */
    public static <T> T criar(Class<T> c, Object... args) {
        for (java.lang.reflect.Constructor<?> k : c.getDeclaredConstructors()) {
            if (!aceita(k.getParameterTypes(), k.isVarArgs(), args)) continue;
            try {
                k.setAccessible(true);
                return c.cast(k.newInstance(ajustar(k.getParameterTypes(), k.isVarArgs(), args)));
            } catch (InstantiationException | IllegalAccessException e) {
                throw new Erro(e.getMessage());
            } catch (java.lang.reflect.InvocationTargetException e) {
                throw relancar(e);
            }
        }
        if (Arrays.stream(c.getDeclaredConstructors()).allMatch(k -> k.getParameterCount() == 0)) {
            throw new ErroDeTipo("a classe " + nomeDe(c) + " não tem construtor, então não recebe argumentos");
        }
        throw new ErroDeTipo("a classe " + nomeDe(c) + " não tem construtor que aceite " + args.length + " argumento(s)");
    }

    /** Um `qualquer` usado como chave de dicionário ou item de conjunto. */
    private static Object comoChave(Object v) {
        if (v instanceof Double || v instanceof BigInteger || v instanceof BigDecimal || v instanceof Collection<?>
            || v instanceof Map<?, ?> || v instanceof Class<?> || ehFuncao(v)) {
            throw new ErroDeTipo(nomeTipo(v) + " não pode ser chave de dicionário");
        }
        return v;
    }

    /** Um `qualquer` usado onde se espera um inteiro. */
    public static long comoInteiro(Object v) {
        if (v instanceof Double d) {
            if (d != Math.floor(d)) throw errado("esperava inteiro", v);
            return d.longValue();
        }
        if (v instanceof Number n) return n.longValue();
        throw errado("esperava inteiro", v);
    }

    /** Um `qualquer` usado onde se espera um lógico. */
    public static boolean comoLogico(Object v) {
        if (v instanceof Boolean b) return b;
        throw errado("esperava lógico", v);
    }

    /** Um `qualquer` usado onde se espera um caractere. */
    public static char comoCaractere(Object v) {
        if (v instanceof Character c) return c;
        throw errado("esperava caractere", v);
    }

    private static boolean inteiroDinamico(Object v) {
        return v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte;
    }

    /** O nome do tipo nas mensagens das contas e das comparações. */
    static String nomeTipo(Object v) {
        if (v instanceof Class<?>) return "classe";
        return doPrograma(v) ? "objeto" : tipoDe(v);
    }

    /** Um objeto, um registro ou um valor de enumeração das classes do programa. */
    private static boolean doPrograma(Object v) {
        return v != null && !(v instanceof Nativo) && !(v instanceof Class<?>)
            && tipoDe(v).equals(nomeDe(v.getClass()));
    }

    /** A classe de `a` redefine o operador que a tradução chama de `nome`. */
    private static boolean temOperador(Object a, String nome, int parametros) {
        if (!doPrograma(a)) return false;
        for (Class<?> k = a.getClass(); k != null && k != Object.class; k = k.getSuperclass()) {
            for (Method m : k.getDeclaredMethods()) {
                if (m.getName().equals(nome) && m.getParameterCount() == parametros) return true;
            }
        }
        return false;
    }

    private static String nomeDoOperador(String op) {
        return switch (op) {
            case "+" -> "somar";
            case "-" -> "subtrair";
            case "*" -> "multiplicar";
            case "/" -> "dividir";
            case "\\" -> "dividirInteiro";
            case "%" -> "resto";
            case "**" -> "elevar";
            default -> "";
        };
    }

    /** Operação entre valores do tipo `qualquer`, com as regras e as mensagens do Gandr. */
    public static Object operar(String op, Object a, Object b) {
        if (temOperador(a, nomeDoOperador(op), 1)) return chamar(a, nomeDoOperador(op), a.getClass(), b);
        boolean na = inteiroDinamico(a), nb = inteiroDinamico(b);
        if (na && nb) return operar(op, ((Number) a).longValue(), ((Number) b).longValue());
        boolean ga = a instanceof BigInteger, gb = b instanceof BigInteger;
        if (a instanceof BigDecimal || b instanceof BigDecimal) {
            boolean da = na || ga || a instanceof BigDecimal;
            if (op.equals("**") && da && nb) return decPotencia(decimal(a), ((Number) b).longValue());
            if (da && (nb || gb || b instanceof BigDecimal) && !op.equals("**")) {
                return operar(op, decimal(a), decimal(b));
            }
        } else if ((ga || gb) && (ga || na) && (gb || nb)) {
            return operar(op, inteiroGrande(a), inteiroGrande(b));
        } else if ((na || a instanceof Double) && (nb || b instanceof Double)) {
            double x = ((Number) a).doubleValue();
            double y = ((Number) b).doubleValue();
            switch (op) {
                case "+": return x + y;
                case "-": return x - y;
                case "*": return x * y;
                case "/": return dividir(x, y);
                case "%": return resto(x, y);
                case "**": return Math.pow(x, y);
                default: // os de bits e `\` são só para inteiros
            }
        } else if (op.equals("+") && a instanceof String x && b instanceof String y) {
            return x + y;
        } else if (op.equals("+") && a instanceof List<?> x && b instanceof List<?> y) {
            List<Object> r = new ArrayList<>(x);
            r.addAll(y);
            return r;
        }
        throw new ErroDeTipo("o operador `" + op + "` não funciona entre " + nomeTipo(a) + " e " + nomeTipo(b));
    }

    private static long operar(String op, long a, long b) {
        return switch (op) {
            case "+" -> Math.addExact(a, b);
            case "-" -> Math.subtractExact(a, b);
            case "*" -> Math.multiplyExact(a, b);
            case "/", "\\" -> a / b;
            case "%" -> a % b;
            case "**" -> potencia(a, b);
            case "&" -> a & b;
            case "|" -> a | b;
            case "^" -> a ^ b;
            case "<<" -> deslocarEsquerda(a, b);
            default -> deslocarDireita(a, b);
        };
    }

    private static BigInteger operar(String op, BigInteger a, BigInteger b) {
        return switch (op) {
            case "+" -> a.add(b);
            case "-" -> a.subtract(b);
            case "*" -> a.multiply(b);
            case "/", "\\" -> a.divide(b);
            case "%" -> a.remainder(b);
            case "**" -> {
                if (b.signum() < 0) throw new ErroAritmetico("expoente negativo em potência de inteiros");
                yield a.pow(b.intValueExact());
            }
            default -> throw new ErroDeTipo("o operador `" + op + "` não funciona com inteiroGrande");
        };
    }

    private static BigDecimal operar(String op, BigDecimal a, BigDecimal b) {
        return switch (op) {
            case "+" -> decSomar(a, b);
            case "-" -> decSubtrair(a, b);
            case "*" -> decMultiplicar(a, b);
            case "/" -> decDividir(a, b);
            case "%" -> decResto(a, b);
            default -> throw new ErroDeTipo("o operador `" + op + "` não funciona com decimal");
        };
    }

    /** `a / b` entre reais: dividir por zero é erro, e não infinito. */
    public static double dividir(double a, double b) {
        if (b == 0) throw new ErroAritmetico("divisão por zero");
        return a / b;
    }

    /** `a << b`, com `b` de 0 a 63. */
    public static long deslocarEsquerda(long a, long b) {
        return a << casasDeBits(b);
    }

    /** `a >> b`, com `b` de 0 a 63. */
    public static long deslocarDireita(long a, long b) {
        return a >> casasDeBits(b);
    }

    private static int casasDeBits(long n) {
        if (n < 0 || n > 63) {
            throw new ErroAritmetico("não dá para deslocar " + n + " casas: o inteiro tem 64 bits");
        }
        return (int) n;
    }

    /** `-v` de um `qualquer`. */
    public static Object negar(Object v) {
        if (inteiroDinamico(v)) return Math.negateExact(((Number) v).longValue());
        if (v instanceof Double d) return -d;
        if (v instanceof BigInteger g) return g.negate();
        if (v instanceof BigDecimal d) return d.negate();
        if (temOperador(v, "negar", 0)) return chamar(v, "negar", v.getClass());
        if (doPrograma(v)) throw new ErroDeTipo("a classe " + tipoDe(v) + " não define `operador -` (unário)");
        throw new ErroDeTipo("não dá para negar " + nomeTipo(v));
    }

    /** `nao v` de um `qualquer`. */
    public static boolean nao(Object v) {
        if (v instanceof Boolean b) return !b;
        throw new ErroDeTipo("`nao` precisa de lógico, mas recebeu " + nomeTipo(v));
    }

    /** `~v` de um `qualquer`. */
    public static long inverterBits(Object v) {
        if (inteiroDinamico(v)) return ~((Number) v).longValue();
        throw new ErroDeTipo("`~` precisa de inteiro, mas recebeu " + nomeTipo(v));
    }

    /** Uma condição sem tipo declarado: só `falso` é falso. */
    public static boolean vale(Object v) {
        return !Boolean.FALSE.equals(v);
    }

    /** Comparação entre valores do tipo `qualquer`. */
    public static boolean compararDinamico(String op, Object a, Object b) {
        int c = compararValores(a, b, Gandr::nomeTipo);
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
        return m.isEmpty() ? nomeDe(e.getClass()) : m;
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
        final List<String[]> brutos;
        final byte[] bytes;

        Resposta(long estado, List<String[]> cabecalhos, byte[] bytes, String url) {
            this.estado = estado;
            this.brutos = cabecalhos;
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

        public Map<String, Object> cabecalhos() {
            Map<String, Object> d = new LinkedHashMap<>();
            for (String[] c : brutos) d.put(minusculoAscii(c[0]), c[1]);
            return d;
        }

        String cabecalho(String nome) {
            for (int i = brutos.size() - 1; i >= 0; i--) {
                if (brutos.get(i)[0].equalsIgnoreCase(nome)) return brutos.get(i)[1];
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

    public static Object resposta_cabecalho(Object r, Object nome) {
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
        if (n <= 0) throw new ErroAritmetico("o tempo limite precisa ser positivo (em milissegundos), mas é " + n);
        return n;
    }

    static long redirecionamentosDe(Object v) {
        if (v == null) return REDIRECIONAMENTOS_PADRAO;
        long n = inteiroArg(v);
        if (n < 0 || n > 50) throw new ErroAritmetico("redirecionamentos vai de 0 a 50, mas é " + n);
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

    public static Object rede_requisicao(Object... a) {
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

    public static String rede_codificarFormulario(Map<?, ?> d) {
        StringJoiner j = new StringJoiner("&");
        for (Map.Entry<?, ?> e : d.entrySet()) {
            j.add(codificarUrl(comoTexto(e.getKey())) + "=" + codificarUrl(comoTexto(e.getValue())));
        }
        return j.toString();
    }

    public static boolean rede_disponivel() {
        return !ISOLADO;
    }

    /** O https usa o TLS do próprio Java: está disponível onde a rede estiver. */
    public static boolean rede_httpsDisponivel() {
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

    public static void clienteHttp_cabecalho(Object c, Object k, Object v) {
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
            if (s == null) throw new ErroAritmetico("a conexão com " + remoto + " já foi fechada");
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
        if (porta < 0 || porta > 65535) throw new ErroAritmetico("a porta vai de 0 a 65535, mas é " + porta);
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

    public static void conexao_escrever(Object c, Object... a) {
        escreverConexao(c, argumento(a, 0), false);
    }

    public static void conexao_escreverLinha(Object c, Object... a) {
        escreverConexao(c, argumento(a, 0), true);
    }

    public static String conexao_ler(Object c, Object... a) {
        Conexao e = conexao(c);
        int maximo = argumento(a, 0) == null ? 4096 : (int) Math.max(1, Math.min(inteiroArg(a[0]), Integer.MAX_VALUE));
        if (e.buffer.length == 0) e.encher();
        return e.tirar(maximo);
    }

    public static String conexao_lerLinha(Object c) {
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

    public static String conexao_lerTudo(Object c) {
        Conexao e = conexao(c);
        while (e.encher()) {
            if (e.buffer.length > MAIOR_RESPOSTA) throw erroRede("a conexão mandou dados demais", "passou de 64 MiB");
        }
        return e.tirar(e.buffer.length);
    }

    public static void conexao_tempoLimite(Object c, Object... a) {
        Conexao e = conexao(c);
        Object t = argumento(a, 0);
        long ms = t == null ? 0 : tempoDe(t, 0);
        try {
            e.aberta().setSoTimeout((int) Math.min(ms, Integer.MAX_VALUE));
        } catch (java.io.IOException x) {
            throw e.erro("mudar o tempo limite", x);
        }
    }

    public static String conexao_remoto(Object c) {
        return conexao(c).remoto;
    }

    public static String conexao_local(Object c) {
        return conexao(c).local;
    }

    public static void conexao_fechar(Object c) {
        Conexao e = conexao(c);
        if (e.s != null) {
            try {
                e.s.close();
            } catch (java.io.IOException ignorado) {
            }
            e.s = null;
        }
    }

    public static void conexao_finalizar(Object c) {
        conexao_fechar(c);
    }

    public static boolean conexao_fechada(Object c) {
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
            if (s == null) throw new ErroAritmetico("o servidor da porta " + porta + " já foi fechado");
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
        if (porta < 0 || porta > 65535) throw new ErroAritmetico("a porta vai de 0 a 65535, mas é " + porta);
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
                throw new ErroAritmetico("o cabeçalho " + aspas(c[0]) + " da resposta tem quebra de linha");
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
            default -> throw new ErroAritmetico("modo de abertura desconhecido: " + aspas(modo));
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

    public static String arquivos_extensao(String c) {
        String n = nomeDoArquivo(c);
        if (n == null) return "";
        int i = n.lastIndexOf('.');
        return i <= 0 ? "" : n.substring(i + 1);
    }

    public static String arquivos_semExtensao(String c) {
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

    public static boolean arquivos_ePasta(String c) {
        return ePasta(c);
    }

    public static boolean arquivos_eArquivo(String c) {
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

    public static Map<String, String> sistema_variaveis() {
        Map<String, String> r = new LinkedHashMap<>();
        if (ISOLADO) return r;
        List<String> nomes = new ArrayList<>(System.getenv().keySet());
        nomes.sort(Gandr::compararCodigos);
        for (String n : nomes) r.put(n, System.getenv(n));
        return r;
    }

    /** `f(...x)` com `x` de tipo aberto: a cópia da lista, ou o erro do Gandr. */
    @SuppressWarnings("unchecked")
    public static <T> List<T> espalhar(Object v) {
        if (v instanceof List<?> l) return new ArrayList<>((List<T>) l);
        throw new ErroDeTipo("`...` espalha um vetor, mas recebeu " + tipoDe(v));
    }

    /** Uma função: `x -> ...`, `Programa::f` (o Java cria uma classe escondida para elas) ou uma do apoio. */
    private static boolean ehFuncao(Object v) {
        return v != null && v.getClass().isHidden() || v instanceof Function<?, ?> || v instanceof Supplier<?>
            || v instanceof Runnable || v instanceof Consumer<?> || v instanceof BiFunction<?, ?, ?>;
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
        if (v instanceof Correspondencia) return "correspondência";
        if (v instanceof Class<?>) return "classe";
        if (ehFuncao(v)) return "função";
        // as exceções da própria plataforma têm no Gandr o nome do erro que as pega
        if (v instanceof IndexOutOfBoundsException) return "ErroDeIndice";
        if (v instanceof ArithmeticException) return "ErroAritmetico";
        if (v instanceof NumberFormatException) return "ErroDeConversao";
        if (v instanceof NullPointerException) return "ErroDeNulo";
        if (v instanceof ClassCastException) return "ErroDeTipo";
        if (v instanceof StackOverflowError) return "ErroDeEstouroDePilha";
        String n = nomeDe(v.getClass());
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
            return m == null ? nomeDe(e.getClass()) : m;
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
        if (e instanceof ClassCastException) {
            java.util.regex.Matcher r = OUTRA_CLASSE.matcher(m);
            if (r.find()) {
                return "esperava " + nomeNoGandr(r.group(2)) + ", mas recebeu " + nomeNoGandr(r.group(1));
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

    private static final java.util.regex.Pattern OUTRA_CLASSE =
        java.util.regex.Pattern.compile("class (\\S+) cannot be cast to class (\\S+)");

    /** O nome que uma classe do Java tem no Gandr (`java.lang.Long` é `inteiro`). */
    private static String nomeNoGandr(String classe) {
        String n = classe.substring(Math.max(classe.lastIndexOf('.'), classe.lastIndexOf('$')) + 1);
        return switch (n) {
            case "Long", "Integer" -> "inteiro";
            case "Double" -> "real";
            case "String" -> "texto";
            case "Character" -> "caractere";
            case "Boolean" -> "lógico";
            case "BigInteger" -> "inteiroGrande";
            case "BigDecimal" -> "decimal";
            case "List", "ArrayList" -> "vetor";
            case "Map", "LinkedHashMap" -> "dicionário";
            case "Set", "LinkedHashSet" -> "conjunto";
            case "Intervalo" -> "intervalo";
            case "Class" -> "classe";
            case "Function", "BiFunction", "Supplier", "Consumer", "BiConsumer", "Runnable" -> "função";
            default -> n.startsWith("Tupla") ? "tupla" : n;
        };
    }

    /** Aleatório com semente, como `aleatório.semente(n)`. */
    public static Random sorteio = new Random();

    // ----- tempo: datas, durações e cronômetro ---------------------------------------

    static final String[] MESES = {"janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho",
        "agosto", "setembro", "outubro", "novembro", "dezembro"};
    static final String[] DIAS_DA_SEMANA = {"domingo", "segunda-feira", "terça-feira", "quarta-feira",
        "quinta-feira", "sexta-feira", "sábado"};
    /** Fusos com nome (minutos a leste de UTC); o Brasil não tem horário de verão desde 2019. */
    static final String[] FUSOS_NOMES = {"UTC", "Brasília", "São Paulo", "Rio de Janeiro", "Salvador", "Recife",
        "Belém", "Fernando de Noronha", "Manaus", "Cuiabá", "Porto Velho", "Rio Branco"};
    static final int[] FUSOS_MIN = {0, -180, -180, -180, -180, -180, -180, -120, -240, -240, -240, -300};
    static final int BRASILIA = -180;

    /** Dias desde 1/1/1970 para uma data civil (algoritmo de Howard Hinnant). */
    static long diasDeData(long a, long m, long d) {
        if (m <= 2) a -= 1;
        long era = Math.floorDiv(a, 400);
        long yoe = a - era * 400;
        long mp = (m + 9) % 12;
        long doy = (153 * mp + 2) / 5 + d - 1;
        long doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        return era * 146_097 + doe - 719_468;
    }

    /** Data civil (ano, mês, dia) para dias desde 1/1/1970. */
    static long[] dataDeDias(long dias) {
        long z = dias + 719_468;
        long era = Math.floorDiv(z, 146_097);
        long doe = z - era * 146_097;
        long yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        long y = yoe + era * 400;
        long doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        long mp = (5 * doy + 2) / 153;
        long d = doy - (153 * mp + 2) / 5 + 1;
        long m = mp < 10 ? mp + 3 : mp - 9;
        return new long[] {m <= 2 ? y + 1 : y, m, d};
    }

    static boolean bissexto(long a) {
        return (a % 4 == 0 && a % 100 != 0) || a % 400 == 0;
    }

    static long diasNoMes(long a, long m) {
        if (m == 2) return bissexto(a) ? 29 : 28;
        return m == 4 || m == 6 || m == 9 || m == 11 ? 30 : 31;
    }

    static String doisDigitos(long n) {
        return n < 10 && n >= 0 ? "0" + n : Long.toString(n);
    }

    static String textoFuso(int min) {
        if (min == 0) return "UTC";
        char s = min < 0 ? '-' : '+';
        int h = Math.abs(min) / 60, m = Math.abs(min) % 60;
        return m == 0 ? "UTC" + s + h : "UTC" + s + h + ":" + doisDigitos(m);
    }

    /** "+3", "-03:00", "+0530", "-3:30" em minutos (ou nulo se não der para ler). */
    static Long lerDeslocamento(String r) {
        if (r.isEmpty()) return null;
        int sinal;
        if (r.charAt(0) == '+') sinal = 1;
        else if (r.charAt(0) == '-') sinal = -1;
        else return null;
        r = r.substring(1);
        String h, m;
        int i = r.indexOf(':');
        if (i >= 0) {
            h = r.substring(0, i);
            m = r.substring(i + 1);
        } else if (r.length() == 4) {
            h = r.substring(0, 2);
            m = r.substring(2);
        } else {
            h = r;
            m = "0";
        }
        try {
            long hh = Long.parseLong(h), mm = Long.parseLong(m);
            if (hh < 0 || mm < 0 || mm >= 60) return null;
            return sinal * (hh * 60 + mm);
        } catch (NumberFormatException e) {
            return null;
        }
    }

    /** Um fuso: horas (inteiro ou real), o nome de uma capital ou um texto como "UTC-3". */
    static int lerFuso(Object v) {
        long min;
        if (v == null) return BRASILIA;
        if (v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte) {
            long h = ((Number) v).longValue();
            min = Math.abs(h) > Long.MAX_VALUE / 60 ? Long.MAX_VALUE : h * 60;
        } else if (v instanceof Double || v instanceof Float) {
            min = Math.round(((Number) v).doubleValue() * 60);
        } else if (v instanceof String || v instanceof Character) {
            String t = v.toString();
            String alvo = texto_semAcentos(t.trim()).toLowerCase(Locale.ROOT);
            Integer achado = null;
            for (int i = 0; i < FUSOS_NOMES.length; i++) {
                if (texto_semAcentos(FUSOS_NOMES[i]).toLowerCase(Locale.ROOT).equals(alvo)) {
                    achado = FUSOS_MIN[i];
                    break;
                }
            }
            if (achado != null) {
                min = achado;
            } else {
                String r = alvo.startsWith("utc") || alvo.startsWith("gmt") ? alvo.substring(3).trim() : alvo;
                if (r.isEmpty() || r.equals("z")) {
                    min = 0;
                } else {
                    Long d = lerDeslocamento(r);
                    if (d == null) throw new ErroAritmetico("não conheço o fuso horário " + aspas(t));
                    min = d;
                }
            }
        } else {
            throw new ErroDeTipo("o fuso precisa ser um número de horas ou um texto, mas recebeu " + tipoDe(v));
        }
        if (Math.abs(min) > 14 * 60) {
            throw new ErroAritmetico("o fuso " + textoFuso((int) Math.max(-100_000, Math.min(100_000, min)))
                + " está fora da faixa de UTC-14 a UTC+14");
        }
        return (int) min;
    }

    /** Um instante (milissegundos desde 1/1/1970 em UTC) visto num fuso (minutos a leste de UTC). */
    static final class Data implements Nativo, Comparable<Object> {
        final long ms;
        final int fuso;

        Data(long ms, int fuso) {
            this.ms = ms;
            this.fuso = fuso;
        }

        public String tipoGandr() {
            return "data";
        }

        /** ano, mês, dia, hora, minuto, segundo, milissegundo e dia da semana (0 é domingo). */
        long[] campos() {
            long local = ms + fuso * 60_000L;
            long dias = Math.floorDiv(local, 86_400_000L);
            long resto = Math.floorMod(local, 86_400_000L);
            long[] d = dataDeDias(dias);
            return new long[] {d[0], d[1], d[2], resto / 3_600_000, resto / 60_000 % 60, resto / 1000 % 60,
                resto % 1000, Math.floorMod(dias + 4, 7)};
        }

        @Override
        public String toString() {
            return formatarData(this, "dd/mm/aaaa hh:mi:ss");
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Data d && d.ms == ms;
        }

        @Override
        public int hashCode() {
            return Long.hashCode(ms);
        }

        public int compareTo(Object o) {
            if (o instanceof Data d) return Long.compare(ms, d.ms);
            throw new ErroDeTipo("não dá para comparar data com " + tipoDe(o));
        }
    }

    /** Uma duração em milissegundos. */
    static final class Duracao implements Nativo, Comparable<Object> {
        final long ms;

        Duracao(long ms) {
            this.ms = ms;
        }

        public String tipoGandr() {
            return "duração";
        }

        @Override
        public String toString() {
            return duracaoPorExtenso(ms);
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Duracao d && d.ms == ms;
        }

        @Override
        public int hashCode() {
            return Long.hashCode(ms);
        }

        public int compareTo(Object o) {
            if (o instanceof Duracao d) return Long.compare(ms, d.ms);
            throw new ErroDeTipo("não dá para comparar duração com " + tipoDe(o));
        }
    }

    /** Um cronômetro: conta o tempo enquanto roda, em nanossegundos do relógio do sistema. */
    static final class Cronometro implements Nativo {
        Long inicio = System.nanoTime();
        long acumuladoUs;

        public String tipoGandr() {
            return "cronômetro";
        }

        long decorridoUs() {
            return acumuladoUs + (inicio == null ? 0 : (System.nanoTime() - inicio) / 1000);
        }

        @Override
        public String toString() {
            return "<cronômetro " + duracaoPorExtenso(decorridoUs() / 1000) + (inicio != null ? ", rodando>" : ", parado>");
        }
    }

    static String formatarData(Data d, String modelo) {
        long[] c = d.campos();
        String mes = MESES[(int) c[1] - 1];
        String dia = DIAS_DA_SEMANA[(int) c[7]];
        String[][] tokens = {
            {"aaaa", String.format(Locale.ROOT, "%04d", c[0])},
            {"aa", doisDigitos(Math.floorMod(c[0], 100))},
            {"mmmm", mes},
            {"mmm", mes.substring(0, 3)},
            {"mm", doisDigitos(c[1])},
            {"dddd", dia},
            {"ddd", dia.substring(0, 3)},
            {"dd", doisDigitos(c[2])},
            {"hh", doisDigitos(c[3])},
            {"mi", doisDigitos(c[4])},
            {"ss", doisDigitos(c[5])},
        };
        StringBuilder s = new StringBuilder();
        int i = 0;
        fora:
        while (i < modelo.length()) {
            for (String[] t : tokens) {
                if (modelo.startsWith(t[0], i)) {
                    s.append(t[1]);
                    i += t[0].length();
                    continue fora;
                }
            }
            int cp = modelo.codePointAt(i);
            s.appendCodePoint(cp);
            i += Character.charCount(cp);
        }
        return s.toString();
    }

    static String plural(long n, String um, String varios) {
        return n + " " + (n == 1 ? um : varios);
    }

    static String duracaoPorExtenso(long ms) {
        boolean neg = ms < 0;
        ms = Math.abs(ms);
        long[] ns = {ms / 86_400_000, ms / 3_600_000 % 24, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000};
        String[][] nomes = {{"dia", "dias"}, {"hora", "horas"}, {"minuto", "minutos"}, {"segundo", "segundos"},
            {"milissegundo", "milissegundos"}};
        List<String> partes = new ArrayList<>();
        for (int i = 0; i < ns.length; i++) {
            if (ns[i] > 0) partes.add(plural(ns[i], nomes[i][0], nomes[i][1]));
        }
        String s;
        if (partes.isEmpty()) s = "0 segundos";
        else if (partes.size() == 1) s = partes.get(0);
        else s = String.join(", ", partes.subList(0, partes.size() - 1)) + " e " + partes.get(partes.size() - 1);
        return neg ? "menos " + s : s;
    }

    static String duracaoRelogio(long ms) {
        String neg = ms < 0 ? "-" : "";
        ms = Math.abs(ms);
        long dias = ms / 86_400_000;
        String base = doisDigitos(ms / 3_600_000 % 24) + ":" + doisDigitos(ms / 60_000 % 60) + ":"
            + doisDigitos(ms / 1000 % 60);
        if (ms % 1000 != 0) base += "." + String.format(Locale.ROOT, "%03d", ms % 1000);
        return dias > 0 ? neg + dias + "d " + base : neg + base;
    }

    static Data criarData(long ano, long mes, long dia, long h, long mi, long s, int fuso) {
        if (mes < 1 || mes > 12) throw new ErroAritmetico("mês " + mes + " não existe (vai de 1 a 12)");
        if (ano < -9999 || ano > 9999) {
            throw new ErroAritmetico("ano " + ano + " fora da faixa aceita (de -9999 a 9999)");
        }
        if (dia < 1 || dia > diasNoMes(ano, mes)) {
            throw new ErroAritmetico("o dia " + dia + " não existe em " + MESES[(int) mes - 1] + " de " + ano);
        }
        if (h < 0 || h >= 24 || mi < 0 || mi >= 60 || s < 0 || s >= 60) {
            throw new ErroAritmetico("horário inválido: " + doisDigitos(h) + ":" + doisDigitos(mi) + ":" + doisDigitos(s));
        }
        long local = ((diasDeData(ano, mes, dia) * 24 + h) * 60 + mi) * 60 + s;
        return new Data((local - fuso * 60L) * 1000, fuso);
    }

    static Long numeroData(String s) {
        try {
            return Long.parseLong(s.trim());
        } catch (NumberFormatException e) {
            return null;
        }
    }

    /** "15/12/2026", "15/12/2026 14:30[:00]" ou "2026-12-15[T14:30:00][Z|-03:00]". */
    static Data lerDataTexto(String t, int fusoPadrao) {
        t = t.trim();
        int sep = -1;
        for (int i = 0; i < t.length(); i++) {
            if (t.charAt(i) == 'T' || t.charAt(i) == ' ') {
                sep = i;
                break;
            }
        }
        String data = sep < 0 ? t : t.substring(0, sep);
        String resto = sep < 0 ? "" : t.substring(sep + 1).trim();
        String[] p = data.contains("/") ? data.split("/", -1) : data.split("-", -1);
        if (p.length != 3) return null;
        Long ano, mes, dia;
        if (data.contains("/")) {
            ano = numeroData(p[2]);
            mes = numeroData(p[1]);
            dia = numeroData(p[0]);
        } else {
            ano = numeroData(p[0]);
            mes = numeroData(p[1]);
            dia = numeroData(p[2]);
        }
        if (ano == null || mes == null || dia == null) return null;
        int fuso = fusoPadrao;
        String hora = resto;
        if (resto.endsWith("Z")) {
            fuso = 0;
            hora = resto.substring(0, resto.length() - 1);
        } else {
            int i = Math.max(resto.lastIndexOf('+'), resto.lastIndexOf('-'));
            if (i >= 0) {
                Long d = lerDeslocamento(resto.substring(i));
                if (d == null) return null;
                fuso = (int) (long) d;
                hora = resto.substring(0, i);
            }
        }
        long h = 0, mi = 0, s = 0;
        if (!hora.isEmpty()) {
            String[] q = hora.split(":", -1);
            Long a, b, c = 0L;
            if (q.length == 2) {
                a = numeroData(q[0]);
                b = numeroData(q[1]);
            } else if (q.length == 3) {
                a = numeroData(q[0]);
                b = numeroData(q[1]);
                int ponto = q[2].indexOf('.');
                c = numeroData(ponto < 0 ? q[2] : q[2].substring(0, ponto));
            } else {
                return null;
            }
            if (a == null || b == null || c == null) return null;
            h = a;
            mi = b;
            s = c;
        }
        try {
            return criarData(ano, mes, dia, h, mi, s, fuso);
        } catch (ErroAritmetico e) {
            return null;
        }
    }

    static Data dataDe(Object d) {
        if (d instanceof Data x) return x;
        throw new ErroDeTipo("esperava uma data, mas recebeu " + tipoDe(d));
    }

    static Duracao duracaoDe(Object d) {
        if (d instanceof Duracao x) return x;
        throw new ErroDeTipo("esperava uma duração, mas recebeu " + tipoDe(d));
    }

    static Cronometro cronometroDe(Object c) {
        if (c instanceof Cronometro x) return x;
        throw new ErroDeTipo("esperava um cronômetro, mas recebeu " + tipoDe(c));
    }

    static Data somarMs(Data d, long ms) {
        return new Data(Math.addExact(d.ms, ms), d.fuso);
    }

    static long msDeReal(double ms) {
        if (!Double.isFinite(ms) || Math.abs(ms) > 9.0e15) throw new ErroAritmetico("estouro: o número ficou grande demais");
        return Math.round(ms);
    }

    public static Data tempo_dataHora(Object... a) {
        return new Data((long) Math.floor(System.currentTimeMillis()), lerFuso(argumento(a, 0)));
    }

    public static Data tempo_criarData(Object... a) {
        Object h = argumento(a, 3), mi = argumento(a, 4), s = argumento(a, 5);
        return criarData(inteiroArg(argumento(a, 0)), inteiroArg(argumento(a, 1)), inteiroArg(argumento(a, 2)),
            h == null ? 0 : inteiroArg(h), mi == null ? 0 : inteiroArg(mi), s == null ? 0 : inteiroArg(s),
            lerFuso(argumento(a, 6)));
    }

    public static Data tempo_lerData(Object... a) {
        String t = textoArg(argumento(a, 0));
        Data d = lerDataTexto(t, lerFuso(argumento(a, 1)));
        if (d == null) throw new ErroDeConversao("não consegui ler a data " + aspas(t));
        return d;
    }

    public static Duracao tempo_duracao(Object... a) {
        double[] fatores = {86_400_000.0, 3_600_000.0, 60_000.0, 1000.0, 1.0};
        double ms = 0;
        for (int i = 0; i < fatores.length; i++) {
            Object v = argumento(a, i);
            if (v != null) ms += real(v) * fatores[i];
        }
        return new Duracao(msDeReal(ms));
    }

    public static Cronometro tempo_cronometro(Object... a) {
        return new Cronometro();
    }

    public static List<String> tempo_fusos(Object... a) {
        return new ArrayList<>(Arrays.asList(FUSOS_NOMES));
    }

    public static String tempo_nomeDoMes(Object... a) {
        long m = inteiroArg(argumento(a, 0));
        if (m < 1 || m > 12) throw new ErroAritmetico("mês " + m + " não existe (vai de 1 a 12)");
        return MESES[(int) m - 1];
    }

    public static String tempo_nomeDoDia(Object... a) {
        long d = inteiroArg(argumento(a, 0));
        if (d < 0 || d > 6) {
            throw new ErroAritmetico("dia da semana " + d + " não existe (vai de 0, domingo, a 6, sábado)");
        }
        return DIAS_DA_SEMANA[(int) d];
    }

    public static List<String> tempo_meses(Object... a) {
        return new ArrayList<>(Arrays.asList(MESES));
    }

    public static List<String> tempo_diasDaSemana(Object... a) {
        return new ArrayList<>(Arrays.asList(DIAS_DA_SEMANA));
    }

    public static boolean tempo_eBissexto(Object... a) {
        return bissexto(inteiroArg(argumento(a, 0)));
    }

    public static long tempo_diasNoMes(Object... a) {
        long ano = inteiroArg(argumento(a, 0)), m = inteiroArg(argumento(a, 1));
        if (m < 1 || m > 12) throw new ErroAritmetico("mês " + m + " não existe (vai de 1 a 12)");
        return diasNoMes(ano, m);
    }

    public static long data_ano(Object d, Object... a) {
        return dataDe(d).campos()[0];
    }

    public static long data_mes(Object d, Object... a) {
        return dataDe(d).campos()[1];
    }

    public static long data_dia(Object d, Object... a) {
        return dataDe(d).campos()[2];
    }

    public static long data_hora(Object d, Object... a) {
        return dataDe(d).campos()[3];
    }

    public static long data_minuto(Object d, Object... a) {
        return dataDe(d).campos()[4];
    }

    public static long data_segundo(Object d, Object... a) {
        return dataDe(d).campos()[5];
    }

    public static long data_milissegundo(Object d, Object... a) {
        return dataDe(d).campos()[6];
    }

    public static long data_diaDaSemana(Object d, Object... a) {
        return dataDe(d).campos()[7];
    }

    public static long data_diaDoAno(Object d, Object... a) {
        long[] c = dataDe(d).campos();
        return diasDeData(c[0], c[1], c[2]) - diasDeData(c[0], 1, 1) + 1;
    }

    public static String data_nomeDoDia(Object d, Object... a) {
        return DIAS_DA_SEMANA[(int) dataDe(d).campos()[7]];
    }

    public static String data_nomeDoMes(Object d, Object... a) {
        return MESES[(int) dataDe(d).campos()[1] - 1];
    }

    public static String data_fuso(Object d, Object... a) {
        return textoFuso(dataDe(d).fuso);
    }

    public static Data data_noFuso(Object d, Object... a) {
        Data x = dataDe(d);
        return new Data(x.ms, lerFuso(argumento(a, 0)));
    }

    public static String data_formatar(Object d, Object... a) {
        Object m = argumento(a, 0);
        return formatarData(dataDe(d), m == null ? "dd/mm/aaaa hh:mi:ss" : textoArg(m));
    }

    public static String data_porExtenso(Object d, Object... a) {
        long[] c = dataDe(d).campos();
        return DIAS_DA_SEMANA[(int) c[7]] + ", " + c[2] + " de " + MESES[(int) c[1] - 1] + " de " + c[0];
    }

    public static String data_paraISO(Object d, Object... a) {
        Data x = dataDe(d);
        long[] c = x.campos();
        String fuso;
        if (x.fuso == 0) {
            fuso = "Z";
        } else {
            int m = Math.abs(x.fuso);
            fuso = (x.fuso < 0 ? "-" : "+") + doisDigitos(m / 60) + ":" + doisDigitos(m % 60);
        }
        return String.format(Locale.ROOT, "%04d", c[0]) + "-" + doisDigitos(c[1]) + "-" + doisDigitos(c[2]) + "T"
            + doisDigitos(c[3]) + ":" + doisDigitos(c[4]) + ":" + doisDigitos(c[5]) + fuso;
    }

    public static String data_paraTexto(Object d, Object... a) {
        return formatarData(dataDe(d), "dd/mm/aaaa hh:mi:ss");
    }

    public static long data_timestamp(Object d, Object... a) {
        return Math.floorDiv(dataDe(d).ms, 1000);
    }

    public static Data data_somar(Object d, Object... a) {
        return somarMs(dataDe(d), duracaoDe(argumento(a, 0)).ms);
    }

    public static Data data_somarDias(Object d, Object... a) {
        return somarMs(dataDe(d), Math.multiplyExact(inteiroArg(argumento(a, 0)), 86_400_000L));
    }

    public static Data data_somarMeses(Object d, Object... a) {
        // mantém o dia, ou o último dia do mês quando ele não existe (31/01 + 1 mês = 28/02)
        Data x = dataDe(d);
        long[] c = x.campos();
        long total = c[0] * 12 + (c[1] - 1) + inteiroArg(argumento(a, 0));
        long ano = Math.floorDiv(total, 12), mes = Math.floorMod(total, 12) + 1;
        long dia = Math.min(c[2], diasNoMes(ano, mes));
        Data r = criarData(ano, mes, dia, c[3], c[4], c[5], x.fuso);
        return new Data(r.ms + c[6], r.fuso);
    }

    public static Object data_subtrair(Object d, Object... a) {
        Data x = dataDe(d);
        Object o = argumento(a, 0);
        if (o instanceof Data y) return new Duracao(x.ms - y.ms);
        return somarMs(x, -duracaoDe(o).ms);
    }

    public static long data_comparar(Object d, Object... a) {
        return Long.signum(Long.compare(dataDe(d).ms, dataDe(argumento(a, 0)).ms));
    }

    public static boolean data_eBissexto(Object d, Object... a) {
        return bissexto(dataDe(d).campos()[0]);
    }

    public static double duracao_emDias(Object d, Object... a) {
        return duracaoDe(d).ms / 86_400_000.0;
    }

    public static double duracao_emHoras(Object d, Object... a) {
        return duracaoDe(d).ms / 3_600_000.0;
    }

    public static double duracao_emMinutos(Object d, Object... a) {
        return duracaoDe(d).ms / 60_000.0;
    }

    public static double duracao_emSegundos(Object d, Object... a) {
        return duracaoDe(d).ms / 1000.0;
    }

    public static long duracao_emMilissegundos(Object d, Object... a) {
        return duracaoDe(d).ms;
    }

    public static Duracao duracao_somar(Object d, Object... a) {
        return new Duracao(Math.addExact(duracaoDe(d).ms, duracaoDe(argumento(a, 0)).ms));
    }

    public static Duracao duracao_subtrair(Object d, Object... a) {
        return new Duracao(Math.subtractExact(duracaoDe(d).ms, duracaoDe(argumento(a, 0)).ms));
    }

    public static Duracao duracao_multiplicar(Object d, Object... a) {
        return new Duracao(msDeReal(duracaoDe(d).ms * real(argumento(a, 0))));
    }

    public static String duracao_formatar(Object d, Object... a) {
        return duracaoRelogio(duracaoDe(d).ms);
    }

    public static String duracao_paraTexto(Object d, Object... a) {
        return duracaoPorExtenso(duracaoDe(d).ms);
    }

    public static void cronometro_parar(Object c, Object... a) {
        Cronometro x = cronometroDe(c);
        if (x.inicio != null) {
            x.acumuladoUs += (System.nanoTime() - x.inicio) / 1000;
            x.inicio = null;
        }
    }

    public static void cronometro_continuar(Object c, Object... a) {
        Cronometro x = cronometroDe(c);
        if (x.inicio == null) x.inicio = System.nanoTime();
    }

    public static void cronometro_zerar(Object c, Object... a) {
        Cronometro x = cronometroDe(c);
        x.acumuladoUs = 0;
        if (x.inicio != null) x.inicio = System.nanoTime();
    }

    public static Duracao cronometro_decorrido(Object c, Object... a) {
        return new Duracao(cronometroDe(c).decorridoUs() / 1000);
    }

    public static long cronometro_milissegundos(Object c, Object... a) {
        return cronometroDe(c).decorridoUs() / 1000;
    }

    public static double cronometro_segundos(Object c, Object... a) {
        return cronometroDe(c).decorridoUs() / 1e6;
    }

    public static boolean cronometro_rodando(Object c, Object... a) {
        return cronometroDe(c).inicio != null;
    }

    // ----- matemática.fração ----------------------------------------------------------

    /** Fração sempre simplificada, com o sinal no numerador. */
    static final class Fracao implements Nativo, Comparable<Object> {
        final long num;
        final long den;

        Fracao(long num, long den) {
            this.num = num;
            this.den = den;
        }

        public String tipoGandr() {
            return "fração";
        }

        @Override
        public String toString() {
            return den == 1 ? Long.toString(num) : num + "/" + den;
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Fracao f && f.num == num && f.den == den;
        }

        @Override
        public int hashCode() {
            return Long.hashCode(num) * 31 + Long.hashCode(den);
        }

        public int compareTo(Object o) {
            Fracao f = fracaoDe(o);
            return BigInteger.valueOf(num).multiply(BigInteger.valueOf(f.den))
                .compareTo(BigInteger.valueOf(f.num).multiply(BigInteger.valueOf(den)));
        }
    }

    static Fracao novaFracao(BigInteger num, BigInteger den) {
        if (den.signum() == 0) throw new ErroAritmetico("fração com denominador zero");
        BigInteger g = num.gcd(den);
        if (g.signum() == 0) g = BigInteger.ONE;
        BigInteger n = num.divide(g), d = den.divide(g);
        if (d.signum() < 0) {
            n = n.negate();
            d = d.negate();
        }
        if (n.bitLength() > 63 || d.bitLength() > 63) throw new ErroAritmetico("estouro: a fração ficou grande demais");
        return new Fracao(n.longValue(), d.longValue());
    }

    static Fracao novaFracao(long num, long den) {
        return novaFracao(BigInteger.valueOf(num), BigInteger.valueOf(den));
    }

    /** Aproxima um real por uma fração (frações contínuas, denominador até 10^9). */
    static Fracao fracaoDeReal(double x) {
        if (!Double.isFinite(x)) throw new ErroAritmetico("não dá para escrever " + texto(x) + " como fração");
        long h0 = 0, h1 = 1, k0 = 1, k1 = 0;
        double r = x;
        for (int i = 0; i < 64; i++) {
            double a = Math.floor(r);
            if (Math.abs(a) > 1e15) break;
            long ai = (long) a;
            long h2 = ai * h1 + h0, k2 = ai * k1 + k0;
            if (k2 > 1_000_000_000L) break;
            h0 = h1;
            h1 = h2;
            k0 = k1;
            k1 = k2;
            double resto = r - ai;
            if (Math.abs(resto) < 1e-12 || Math.abs((double) h1 / k1 - x) < 1e-12) break;
            r = 1.0 / resto;
        }
        return novaFracao(h1, k1);
    }

    /** Uma fração ou um inteiro como fração. */
    static Fracao fracaoDe(Object v) {
        if (v instanceof Fracao f) return f;
        if (v instanceof Long || v instanceof Integer || v instanceof Short || v instanceof Byte) {
            return new Fracao(((Number) v).longValue(), 1);
        }
        if (v == null) throw new ErroDeTipo("faltou uma fração");
        throw new ErroDeTipo("esperava uma fração ou um inteiro, mas recebeu " + tipoDe(v));
    }

    public static Fracao matematica_fracao(Object... a) {
        Object x = argumento(a, 0), y = argumento(a, 1);
        if (y == null && (x instanceof Double || x instanceof Float)) return fracaoDeReal(((Number) x).doubleValue());
        if (y == null && x instanceof String t) {
            int i = t.indexOf('/');
            String n = i < 0 ? t : t.substring(0, i), d = i < 0 ? "1" : t.substring(i + 1);
            Long ln = lerInteiroFracao(n), ld = lerInteiroFracao(d);
            if (ln == null || ld == null) throw new ErroDeConversao("não dá para ler " + aspas(t) + " como fração");
            return novaFracao(ln, ld);
        }
        return novaFracao(inteiroArg(x), y == null ? 1 : inteiroArg(y));
    }

    static Long lerInteiroFracao(String t) {
        t = t.trim().replace("_", "");
        if (t.startsWith("+")) t = t.substring(1);
        try {
            return Long.parseLong(t);
        } catch (NumberFormatException e) {
            return null;
        }
    }

    static BigInteger grande(long n) {
        return BigInteger.valueOf(n);
    }

    public static long fracao_numerador(Object f, Object... a) {
        return fracaoDe(f).num;
    }

    public static long fracao_denominador(Object f, Object... a) {
        return fracaoDe(f).den;
    }

    public static Fracao fracao_somar(Object f, Object... a) {
        Fracao x = fracaoDe(f), y = fracaoDe(argumento(a, 0));
        return novaFracao(grande(x.num).multiply(grande(y.den)).add(grande(y.num).multiply(grande(x.den))),
            grande(x.den).multiply(grande(y.den)));
    }

    public static Fracao fracao_subtrair(Object f, Object... a) {
        Fracao x = fracaoDe(f), y = fracaoDe(argumento(a, 0));
        return novaFracao(grande(x.num).multiply(grande(y.den)).subtract(grande(y.num).multiply(grande(x.den))),
            grande(x.den).multiply(grande(y.den)));
    }

    public static Fracao fracao_multiplicar(Object f, Object... a) {
        Fracao x = fracaoDe(f), y = fracaoDe(argumento(a, 0));
        return novaFracao(grande(x.num).multiply(grande(y.num)), grande(x.den).multiply(grande(y.den)));
    }

    public static Fracao fracao_dividir(Object f, Object... a) {
        Fracao x = fracaoDe(f), y = fracaoDe(argumento(a, 0));
        if (y.num == 0) throw new ErroAritmetico("divisão de fração por zero");
        return novaFracao(grande(x.num).multiply(grande(y.den)), grande(x.den).multiply(grande(y.num)));
    }

    public static Fracao fracao_inverso(Object f, Object... a) {
        Fracao x = fracaoDe(f);
        if (x.num == 0) throw new ErroAritmetico("a fração 0 não tem inverso");
        return novaFracao(x.den, x.num);
    }

    public static double fracao_paraReal(Object f, Object... a) {
        Fracao x = fracaoDe(f);
        return (double) x.num / x.den;
    }

    public static String fracao_paraTexto(Object f, Object... a) {
        return fracaoDe(f).toString();
    }

    public static String fracao_misto(Object f, Object... a) {
        Fracao x = fracaoDe(f);
        long q = x.num / x.den, r = Math.abs(x.num % x.den);
        if (r == 0) return Long.toString(q);
        if (q == 0) return x.num + "/" + x.den;
        return q + " " + r + "/" + x.den;
    }

    public static long fracao_comparar(Object f, Object... a) {
        return Integer.signum(fracaoDe(f).compareTo(fracaoDe(argumento(a, 0))));
    }

    // ----- estatística ----------------------------------------------------------------
    // As fórmulas seguem as das planilhas (PERCENTIL.INC, DISTORÇÃO, CURT).

    /** Os itens de um vetor (ou tupla), de qualquer tipo. */
    static List<Object> itensQuaisquer(Object v) {
        if (v instanceof List<?> l) return new ArrayList<>(l);
        if (v instanceof Tupla t) return new ArrayList<>(t.itens());
        if (v == null) throw new ErroDeTipo("faltou o vetor de valores");
        throw new ErroDeTipo("os valores precisam vir num vetor, mas recebeu " + tipoDe(v));
    }

    static boolean ehNumeroEstat(Object x) {
        return x instanceof Long || x instanceof Integer || x instanceof Short || x instanceof Byte
            || x instanceof Double || x instanceof Float;
    }

    /** Os itens de um vetor (ou tupla) de números. */
    static List<Object> itensNumeros(Object v, String oQue) {
        List<Object> r;
        if (v instanceof List<?> l) r = new ArrayList<>(l);
        else if (v instanceof Tupla t) r = new ArrayList<>(t.itens());
        else if (v == null) throw new ErroDeTipo("faltou " + oQue);
        else throw new ErroDeTipo(oQue + " precisa ser um vetor de números, mas recebeu " + tipoDe(v));
        for (Object x : r) {
            if (!ehNumeroEstat(x)) throw new ErroDeTipo(oQue + " precisam ser só números, mas recebeu " + tipoDe(x));
        }
        return r;
    }

    static double[] numerosEstat(Object v, String oQue) {
        List<Object> l = itensNumeros(v, oQue);
        double[] r = new double[l.size()];
        for (int i = 0; i < r.length; i++) r[i] = ((Number) l.get(i)).doubleValue();
        return r;
    }

    static double[] dadosEstat(Object v, int minimo, String funcao) {
        double[] r = numerosEstat(v, "os valores");
        if (r.length == 0) throw new ErroAritmetico("estatística." + funcao + ": a coleção está vazia");
        if (r.length < minimo) {
            throw new ErroAritmetico("estatística." + funcao + " precisa de pelo menos " + minimo + " valores, mas recebeu "
                + r.length);
        }
        return r;
    }

    static double[][] parEstat(Object[] a, int minimo, String funcao) {
        double[] x = numerosEstat(argumento(a, 0), "x"), y = numerosEstat(argumento(a, 1), "y");
        if (x.length != y.length) {
            throw new ErroAritmetico("estatística." + funcao + ": x tem " + x.length + " valores e y tem " + y.length
                + "; precisam ter o mesmo tamanho");
        }
        if (x.length < minimo) {
            throw new ErroAritmetico("estatística." + funcao + " precisa de pelo menos " + minimo
                + " pares de valores, mas recebeu " + x.length);
        }
        return new double[][] {x, y};
    }

    static double mediaEstat(double[] v) {
        double s = 0;
        for (double x : v) s += x;
        return s / v.length;
    }

    static double[] ordenadosEstat(double[] v) {
        double[] s = v.clone();
        Arrays.sort(s);
        return s;
    }

    /** Percentil com interpolação linear sobre dados já ordenados. */
    static double percentilEstat(double[] s, double p) {
        double h = (s.length - 1) * p / 100.0;
        int lo = (int) Math.floor(h);
        int hi = Math.min(lo + 1, s.length - 1);
        return s[lo] + (h - lo) * (s[hi] - s[lo]);
    }

    static double somaQuadrados(double[] v) {
        double m = mediaEstat(v), s = 0;
        for (double x : v) s += (x - m) * (x - m);
        return s;
    }

    static double varianciaEstat(double[] v, boolean populacao, String funcao) {
        if (!populacao && v.length < 2) {
            throw new ErroAritmetico("estatística." + funcao + " amostral precisa de pelo menos 2 valores (divide por n - 1)");
        }
        return somaQuadrados(v) / (populacao ? v.length : v.length - 1);
    }

    static boolean populacaoEstat(Object v) {
        if (v == null) return false;
        if (v instanceof Boolean b) return b;
        throw new ErroDeTipo("população precisa ser lógico, mas recebeu " + tipoDe(v));
    }

    static double somaProdutos(double[] x, double[] y) {
        double mx = mediaEstat(x), my = mediaEstat(y), s = 0;
        for (int i = 0; i < x.length; i++) s += (x[i] - mx) * (y[i] - my);
        return s;
    }

    static double pearson(double[] x, double[] y) {
        double sx = somaQuadrados(x), sy = somaQuadrados(y);
        if (sx == 0 || sy == 0) {
            throw new ErroAritmetico("a correlação não existe quando um dos vetores tem todos os valores iguais");
        }
        return Math.max(-1.0, Math.min(1.0, somaProdutos(x, y) / Math.sqrt(sx * sy)));
    }

    /** Postos (1 para o menor), com a média dos postos nos empates. */
    static double[] postosEstat(double[] v) {
        Integer[] idx = new Integer[v.length];
        for (int i = 0; i < idx.length; i++) idx[i] = i;
        Arrays.sort(idx, (a, b) -> Double.compare(v[a], v[b]));
        double[] r = new double[v.length];
        int i = 0;
        while (i < idx.length) {
            int j = i;
            while (j + 1 < idx.length && v[idx[j + 1]] == v[idx[i]]) j++;
            double posto = (i + j) / 2.0 + 1.0;
            for (int k = i; k <= j; k++) r[idx[k]] = posto;
            i = j + 1;
        }
        return r;
    }

    /** (inclinação, intercepto, r²) da reta de mínimos quadrados. */
    static double[] regressaoEstat(double[] x, double[] y) {
        double sxx = somaQuadrados(x);
        if (sxx == 0) throw new ErroAritmetico("a regressão precisa de pelo menos dois valores diferentes de x");
        double sxy = somaProdutos(x, y), syy = somaQuadrados(y);
        double b = sxy / sxx;
        double r2 = syy == 0 ? 1.0 : Math.min(sxy * sxy / (sxx * syy), 1.0);
        return new double[] {b, mediaEstat(y) - b * mediaEstat(x), r2};
    }

    static List<Double> listaReais(double[] v) {
        List<Double> r = new ArrayList<>(v.length);
        for (double x : v) r.add(x);
        return r;
    }

    /** Função erro complementar: série de Taylor perto de zero e fração contínua longe dele. */
    static double erfc(double x) {
        if (x < 0) return 2.0 - erfc(-x);
        if (x < 2.5) {
            double termo = x, soma = x, x2 = x * x, n = 0;
            while (true) {
                n += 1;
                termo *= -x2 / n;
                double t = termo / (2 * n + 1);
                soma += t;
                if (Math.abs(t) <= 1e-17 * Math.abs(soma) || n > 200) break;
            }
            return 1.0 - 2.0 / Math.sqrt(Math.PI) * soma;
        }
        double f = x;
        for (int k = 80; k >= 1; k--) f = x + (k / 2.0) / f;
        return Math.exp(-x * x) / Math.sqrt(Math.PI) / f;
    }

    static double normalAcumulada(double z) {
        return 0.5 * erfc(-z / Math.sqrt(2.0));
    }

    static double normalDensidade(double z) {
        return Math.exp(-0.5 * z * z) / Math.sqrt(2 * Math.PI);
    }

    /** Inversa da normal padrão: aproximação de Acklam e um passo de Halley. */
    static double normalInversa(double p) {
        double[] A = {-3.969683028665376e1, 2.209460984245205e2, -2.759285104469687e2, 1.38357751867269e2,
            -3.066479806614716e1, 2.506628277459239};
        double[] B = {-5.447609879822406e1, 1.615858368580409e2, -1.556989798598866e2, 6.680131188771972e1,
            -1.328068155288572e1};
        double[] C = {-7.784894002430293e-3, -3.223964580411365e-1, -2.400758277161838, -2.549732539343734,
            4.374664141464968, 2.938163982698783};
        double[] D = {7.784695709041462e-3, 3.224671290700398e-1, 2.445134137142996, 3.754408661907416};
        double baixo = 0.02425, x;
        if (p < baixo) {
            double q = Math.sqrt(-2 * Math.log(p));
            x = (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
                / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1);
        } else if (p <= 1 - baixo) {
            double q = p - 0.5, r = q * q;
            x = (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
                / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1);
        } else {
            double q = Math.sqrt(-2 * Math.log(1 - p));
            x = -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
                / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1);
        }
        double e = normalAcumulada(x) - p;
        double u = e * Math.sqrt(2 * Math.PI) * Math.exp(x * x / 2);
        return x - u / (1 + x * u / 2);
    }

    static double[] mediaDesvio(Object[] a, int i) {
        Object m = argumento(a, i), s = argumento(a, i + 1);
        double mm = m == null ? 0.0 : real(m), ss = s == null ? 1.0 : real(s);
        if (ss <= 0 || !Double.isFinite(ss)) {
            throw new ErroAritmetico("o desvio padrão precisa ser positivo, mas é " + texto(ss));
        }
        return new double[] {mm, ss};
    }

    static double probEstat(double p) {
        if (!(p >= 0 && p <= 1)) throw new ErroAritmetico("a probabilidade precisa estar entre 0 e 1, mas é " + texto(p));
        return p;
    }

    static double lnFatorial(long n) {
        double s = 0;
        for (long i = 2; i <= n; i++) s += Math.log(i);
        return s;
    }

    static double binomialEstat(long k, long n, double p) {
        if (k < 0 || k > n) return 0.0;
        if (p == 0) return k == 0 ? 1.0 : 0.0;
        if (p == 1) return k == n ? 1.0 : 0.0;
        long k2 = Math.min(k, n - k);
        if (n <= 1000) {
            double c = 1.0;
            for (long i = 1; i <= k2; i++) c = c * (n - k2 + i) / i;
            return Math.rint(c) * potenciaInteira(p, k) * potenciaInteira(1 - p, n - k);
        }
        double lnC = 0;
        for (long i = 1; i <= k2; i++) lnC += Math.log((double) (n - k2 + i) / i);
        return Math.exp(lnC + k * Math.log(p) + (n - k) * Math.log(1 - p));
    }

    /** x^n com n inteiro, multiplicando como o `powi` do Rust. */
    /** Como o `powi` do Rust: multiplica, em vez de passar pelo logaritmo. */
    static double potenciaInteira(double x, long n) {
        double r = 1;
        for (long e = Math.abs(n); e > 0; e >>= 1) {
            if ((e & 1) == 1) {
                r *= x;
            }
            x *= x;
        }
        return n < 0 ? 1 / r : r;
    }

    static double poissonEstat(long k, double l) {
        if (k < 0) return 0.0;
        if (l == 0) return k == 0 ? 1.0 : 0.0;
        if (k <= 170) {
            double fatorial = 1;
            for (long i = 2; i <= k; i++) fatorial *= i;
            double r = potenciaInteira(l, k) * Math.exp(-l) / fatorial;
            if (Double.isFinite(r) && r > 0) return r;
        }
        return Math.exp(k * Math.log(l) - l - lnFatorial(k));
    }

    static void limiteContagem(long k, String oQue) {
        if (k > 10_000_000) throw new ErroAritmetico(oQue + " grande demais (" + k + ")");
    }

    /** Ordem para contar: números pelo valor, depois textos, depois o resto pelo texto que `escreva` mostra. */
    static int ordemContagem(Object a, Object b) {
        int ga = ehNumeroEstat(a) ? 0 : a instanceof String ? 1 : 2;
        int gb = ehNumeroEstat(b) ? 0 : b instanceof String ? 1 : 2;
        if (ga == 1 && gb == 1) return compararCodigos((String) a, (String) b);
        if (ga == 0 && gb == 0) return Double.compare(((Number) a).doubleValue(), ((Number) b).doubleValue()) ;
        if (ga != gb) return Integer.compare(ga, gb);
        return compararCodigos(texto(a), texto(b));
    }

    /** Os valores distintos em ordem crescente, com a contagem de cada um. */
    static List<Object[]> contagensEstat(List<Object> v) {
        List<Object> s = new ArrayList<>(v);
        s.sort(Gandr::ordemContagem);
        List<Object[]> r = new ArrayList<>();
        for (Object x : s) {
            if (!r.isEmpty() && ordemContagem(r.get(r.size() - 1)[0], x) == 0) {
                r.get(r.size() - 1)[1] = (Long) r.get(r.size() - 1)[1] + 1;
            } else {
                r.add(new Object[] {x, 1L});
            }
        }
        return r;
    }

    static String porCento(double x) {
        return casas(x * 100.0, 1) + "%";
    }

    static int largura(String s) {
        return s.codePointCount(0, s.length());
    }

    static String tabelaFrequencias(List<Object> v) {
        double n = v.size();
        List<String[]> linhas = new ArrayList<>();
        linhas.add(new String[] {"valor", "fi", "fr", "Fi", "Fr"});
        long acum = 0;
        for (Object[] xc : contagensEstat(v)) {
            long c = (Long) xc[1];
            acum += c;
            linhas.add(new String[] {texto(xc[0]), Long.toString(c), porCento(c / n), Long.toString(acum), porCento(acum / n)});
        }
        linhas.add(new String[] {"total", Integer.toString(v.size()), porCento(1.0), "", ""});
        int[] larg = new int[5];
        for (String[] l : linhas) {
            for (int i = 0; i < 5; i++) larg[i] = Math.max(larg[i], largura(l[i]));
        }
        StringBuilder s = new StringBuilder();
        for (String[] l : linhas) {
            StringBuilder linha = new StringBuilder();
            for (int i = 0; i < 5; i++) {
                if (i > 0) linha.append("  ");
                String falta = " ".repeat(larg[i] - largura(l[i]));
                if (i == 0) linha.append(l[i]).append(falta);
                else linha.append(falta).append(l[i]);
            }
            if (s.length() > 0) s.append('\n');
            s.append(linha.toString().replaceAll("\\s+$", ""));
        }
        return s.toString();
    }

    static String curtoEstat(double x) {
        double r = arredondar(x, 2L);
        return texto(r == 0 ? 0.0 : r);
    }

    static String histogramaEstat(double[] v, Long classes, long largura) {
        int n = v.length;
        int k;
        if (classes != null) {
            if (classes < 1 || classes > 100) {
                throw new ErroAritmetico("o histograma aceita de 1 a 100 classes, mas foram pedidas " + classes);
            }
            k = (int) (long) classes;
        } else {
            k = (int) Math.ceil(1.0 + Math.log(n) / Math.log(2));
        }
        if (largura < 1 || largura > 200) {
            throw new ErroAritmetico("a largura do histograma precisa ficar entre 1 e 200, mas é " + largura);
        }
        double[] s = ordenadosEstat(v);
        double min = s[0], max = s[n - 1];
        if (max == min) k = 1;
        double h = max == min ? 1.0 : (max - min) / k;
        int[] cont = new int[k];
        for (double x : v) cont[Math.min((int) Math.floor((x - min) / h), k - 1)]++;
        int maior = 1;
        for (int c : cont) maior = Math.max(maior, c);
        String[] rotulos = new String[k];
        int lr = 0;
        for (int i = 0; i < k; i++) {
            double a = min + h * i;
            double b = i + 1 == k ? Math.max(max, a + h * (max == min ? 1 : 0)) : min + h * (i + 1);
            rotulos[i] = "[" + curtoEstat(a) + ", " + curtoEstat(b) + (i + 1 == k ? "]" : ")");
            lr = Math.max(lr, largura(rotulos[i]));
        }
        StringBuilder saida = new StringBuilder();
        for (int i = 0; i < k; i++) {
            int c = cont[i];
            int barras = c == 0 ? 0 : (int) Math.max(1, Math.round((double) c * largura / maior));
            String barra = barras > 0 ? "#".repeat(barras) + " " : "";
            if (saida.length() > 0) saida.append('\n');
            saida.append(rotulos[i]).append(" ".repeat(lr - largura(rotulos[i]))).append(' ').append(barra).append(c);
        }
        return saida.toString();
    }

    public static double estatistica_media(Object... a) {
        return mediaEstat(dadosEstat(argumento(a, 0), 1, "média"));
    }

    public static double estatistica_mediaPonderada(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 1, "médiaPonderada");
        double[] p = numerosEstat(argumento(a, 1), "os pesos");
        if (p.length != v.length) {
            throw new ErroAritmetico("há " + v.length + " valores e " + p.length + " pesos; precisam ser a mesma quantidade");
        }
        double total = 0, s = 0;
        for (int i = 0; i < v.length; i++) {
            total += p[i];
            s += v[i] * p[i];
        }
        if (total == 0) throw new ErroAritmetico("a soma dos pesos é zero");
        return s / total;
    }

    public static double estatistica_mediaGeometrica(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 1, "médiaGeométrica");
        double s = 0;
        for (double x : v) {
            if (x <= 0) throw new ErroAritmetico("a média geométrica só vale para valores positivos");
            s += Math.log(x);
        }
        return Math.exp(s / v.length);
    }

    public static double estatistica_mediaHarmonica(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 1, "médiaHarmônica");
        double s = 0;
        for (double x : v) {
            if (x <= 0) throw new ErroAritmetico("a média harmônica só vale para valores positivos");
            s += 1.0 / x;
        }
        return v.length / s;
    }

    public static double estatistica_mediana(Object... a) {
        return percentilEstat(ordenadosEstat(dadosEstat(argumento(a, 0), 1, "mediana")), 50.0);
    }

    public static List<Object> estatistica_moda(Object... a) {
        List<Object> v = itensQuaisquer(argumento(a, 0));
        if (v.isEmpty()) throw new ErroAritmetico("estatística.moda: a coleção está vazia");
        List<Object[]> c = contagensEstat(v);
        long maior = 0;
        for (Object[] x : c) maior = Math.max(maior, (Long) x[1]);
        List<Object> r = new ArrayList<>();
        for (Object[] x : c) {
            if ((Long) x[1] == maior) r.add(x[0]);
        }
        return r;
    }

    @SuppressWarnings("unchecked")
    public static <T> List<T> estatistica_moda(List<T> v) {
        return (List<T>) estatistica_moda(new Object[] {v});
    }

    public static double estatistica_amplitude(Object... a) {
        double[] s = ordenadosEstat(dadosEstat(argumento(a, 0), 1, "amplitude"));
        return s[s.length - 1] - s[0];
    }

    public static double estatistica_minimo(Object... a) {
        return ordenadosEstat(dadosEstat(argumento(a, 0), 1, "mínimo"))[0];
    }

    public static double estatistica_maximo(Object... a) {
        double[] s = ordenadosEstat(dadosEstat(argumento(a, 0), 1, "máximo"));
        return s[s.length - 1];
    }

    public static double estatistica_soma(Object... a) {
        double s = 0;
        for (double x : numerosEstat(argumento(a, 0), "os valores")) s += x;
        return s;
    }

    public static double estatistica_variancia(Object... a) {
        return varianciaEstat(dadosEstat(argumento(a, 0), 1, "variância"), populacaoEstat(argumento(a, 1)), "variância");
    }

    public static double estatistica_desvioPadrao(Object... a) {
        return Math.sqrt(varianciaEstat(dadosEstat(argumento(a, 0), 1, "desvioPadrão"), populacaoEstat(argumento(a, 1)),
            "desvioPadrão"));
    }

    public static double estatistica_varianciaPopulacional(Object... a) {
        return varianciaEstat(dadosEstat(argumento(a, 0), 1, "variânciaPopulacional"), true, "variânciaPopulacional");
    }

    public static double estatistica_desvioPadraoPopulacional(Object... a) {
        return Math.sqrt(varianciaEstat(dadosEstat(argumento(a, 0), 1, "desvioPadrãoPopulacional"), true,
            "desvioPadrãoPopulacional"));
    }

    public static double estatistica_coeficienteDeVariacao(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 2, "coeficienteDeVariação");
        double m = mediaEstat(v);
        if (m == 0) throw new ErroAritmetico("o coeficiente de variação não existe com média zero");
        return Math.sqrt(varianciaEstat(v, false, "coeficienteDeVariação")) / m;
    }

    public static double estatistica_erroPadrao(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 2, "erroPadrão");
        return Math.sqrt(varianciaEstat(v, false, "erroPadrão") / v.length);
    }

    public static double estatistica_percentil(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 1, "percentil");
        double p = real(argumento(a, 1));
        if (!(p >= 0 && p <= 100)) throw new ErroAritmetico("o percentil precisa estar entre 0 e 100, mas é " + texto(p));
        return percentilEstat(ordenadosEstat(v), p);
    }

    public static List<Double> estatistica_quartis(Object... a) {
        double[] s = ordenadosEstat(dadosEstat(argumento(a, 0), 1, "quartis"));
        return listaReais(new double[] {percentilEstat(s, 25), percentilEstat(s, 50), percentilEstat(s, 75)});
    }

    public static double estatistica_intervaloInterquartil(Object... a) {
        double[] s = ordenadosEstat(dadosEstat(argumento(a, 0), 1, "intervaloInterquartil"));
        return percentilEstat(s, 75) - percentilEstat(s, 25);
    }

    public static List<Object> estatistica_discrepantes(Object... a) {
        List<Object> v = itensNumeros(argumento(a, 0), "os valores");
        if (v.isEmpty()) throw new ErroAritmetico("estatística.discrepantes: a coleção está vazia");
        double[] s = new double[v.size()];
        for (int i = 0; i < s.length; i++) s[i] = ((Number) v.get(i)).doubleValue();
        s = ordenadosEstat(s);
        double q1 = percentilEstat(s, 25), q3 = percentilEstat(s, 75), iiq = q3 - q1;
        double lo = q1 - 1.5 * iiq, hi = q3 + 1.5 * iiq;
        List<Object> r = new ArrayList<>();
        for (Object x : v) {
            double d = ((Number) x).doubleValue();
            if (d < lo || d > hi) r.add(x);
        }
        return r;
    }

    @SuppressWarnings("unchecked")
    public static <T> List<T> estatistica_discrepantes(List<T> v) {
        return (List<T>) estatistica_discrepantes(new Object[] {v});
    }

    /** `n` é inteiro e as medidas são reais: o tipo dos valores é o do lugar que os recebe. */
    @SuppressWarnings("unchecked")
    public static <T> Map<String, T> estatistica_resumo(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 1, "resumo");
        double[] s = ordenadosEstat(v);
        Map<String, Object> r = new LinkedHashMap<>();
        r.put("n", (long) v.length);
        r.put("mínimo", s[0]);
        r.put("q1", percentilEstat(s, 25));
        r.put("mediana", percentilEstat(s, 50));
        r.put("q3", percentilEstat(s, 75));
        r.put("máximo", s[s.length - 1]);
        r.put("média", mediaEstat(v));
        r.put("desvioPadrão", v.length > 1 ? Math.sqrt(varianciaEstat(v, false, "resumo")) : null);
        return (Map<String, T>) r;
    }

    public static double estatistica_assimetria(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 3, "assimetria");
        double n = v.length, s = Math.sqrt(varianciaEstat(v, false, "assimetria"));
        if (s == 0) throw new ErroAritmetico("a assimetria não existe quando todos os valores são iguais");
        double m = mediaEstat(v), soma = 0;
        for (double x : v) soma += potenciaInteira((x - m) / s, 3);
        return n / ((n - 1) * (n - 2)) * soma;
    }

    public static double estatistica_curtose(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 4, "curtose");
        double n = v.length, s = Math.sqrt(varianciaEstat(v, false, "curtose"));
        if (s == 0) throw new ErroAritmetico("a curtose não existe quando todos os valores são iguais");
        double m = mediaEstat(v), soma = 0;
        for (double x : v) soma += potenciaInteira((x - m) / s, 4);
        return n * (n + 1) / ((n - 1) * (n - 2) * (n - 3)) * soma - 3 * (n - 1) * (n - 1) / ((n - 2) * (n - 3));
    }

    public static double estatistica_covariancia(Object... a) {
        boolean pop = populacaoEstat(argumento(a, 2));
        double[][] p = parEstat(a, pop ? 1 : 2, "covariancia");
        return somaProdutos(p[0], p[1]) / (pop ? p[0].length : p[0].length - 1);
    }

    public static double estatistica_correlacao(Object... a) {
        double[][] p = parEstat(a, 2, "correlacao");
        return pearson(p[0], p[1]);
    }

    public static double estatistica_spearman(Object... a) {
        double[][] p = parEstat(a, 2, "spearman");
        return pearson(postosEstat(p[0]), postosEstat(p[1]));
    }

    public static List<Double> estatistica_postos(Object... a) {
        return listaReais(postosEstat(numerosEstat(argumento(a, 0), "os valores")));
    }

    public static Map<String, Double> estatistica_regressao(Object... a) {
        double[][] p = parEstat(a, 2, "regressao");
        double[] r = regressaoEstat(p[0], p[1]);
        Map<String, Double> d = new LinkedHashMap<>();
        d.put("inclinação", r[0]);
        d.put("intercepto", r[1]);
        d.put("r2", r[2]);
        return d;
    }

    public static double estatistica_inclinacao(Object... a) {
        double[][] p = parEstat(a, 2, "inclinação");
        return regressaoEstat(p[0], p[1])[0];
    }

    public static double estatistica_intercepto(Object... a) {
        double[][] p = parEstat(a, 2, "intercepto");
        return regressaoEstat(p[0], p[1])[1];
    }

    public static double estatistica_determinacao(Object... a) {
        double[][] p = parEstat(a, 2, "determinação");
        return regressaoEstat(p[0], p[1])[2];
    }

    public static double estatistica_prever(Object... a) {
        double[][] p = parEstat(a, 2, "prever");
        double[] r = regressaoEstat(p[0], p[1]);
        return r[1] + r[0] * real(argumento(a, 2));
    }

    public static double estatistica_zEscore(Object... a) {
        double d = real(argumento(a, 2));
        if (d <= 0) throw new ErroAritmetico("o desvio padrão precisa ser positivo, mas é " + texto(d));
        return (real(argumento(a, 0)) - real(argumento(a, 1))) / d;
    }

    public static List<Double> estatistica_zEscores(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 2, "zEscores");
        double m = mediaEstat(v), s = Math.sqrt(varianciaEstat(v, false, "zEscores"));
        if (s == 0) throw new ErroAritmetico("não dá para padronizar quando todos os valores são iguais (desvio zero)");
        double[] r = new double[v.length];
        for (int i = 0; i < v.length; i++) r[i] = (v[i] - m) / s;
        return listaReais(r);
    }

    public static List<Double> estatistica_padronizar(Object... a) {
        return estatistica_zEscores(a);
    }

    public static List<Double> estatistica_normalizar(Object... a) {
        double[] v = numerosEstat(argumento(a, 0), "os valores");
        if (v.length == 0) return new ArrayList<>();
        double[] s = ordenadosEstat(v);
        double min = s[0], max = s[s.length - 1];
        double[] r = new double[v.length];
        for (int i = 0; i < v.length; i++) r[i] = max == min ? 0.0 : (v[i] - min) / (max - min);
        return listaReais(r);
    }

    public static double estatistica_normal(Object... a) {
        double[] md = mediaDesvio(a, 1);
        return normalDensidade((real(argumento(a, 0)) - md[0]) / md[1]) / md[1];
    }

    public static double estatistica_normalAcumulada(Object... a) {
        double[] md = mediaDesvio(a, 1);
        return normalAcumulada((real(argumento(a, 0)) - md[0]) / md[1]);
    }

    public static double estatistica_normalInversa(Object... a) {
        double p = real(argumento(a, 0));
        if (!(p > 0 && p < 1)) {
            throw new ErroAritmetico("normalInversa precisa de p entre 0 e 1 (sem os extremos), mas recebeu " + texto(p));
        }
        double[] md = mediaDesvio(a, 1);
        return md[0] + md[1] * normalInversa(p);
    }

    public static double estatistica_binomial(Object... a) {
        long k = inteiroArg(argumento(a, 0)), n = inteiroArg(argumento(a, 1));
        double p = probEstat(real(argumento(a, 2)));
        if (n < 0) throw new ErroAritmetico("o número de tentativas não pode ser negativo");
        limiteContagem(n, "número de tentativas");
        return binomialEstat(k, n, p);
    }

    public static double estatistica_binomialAcumulada(Object... a) {
        long k = inteiroArg(argumento(a, 0)), n = inteiroArg(argumento(a, 1));
        double p = probEstat(real(argumento(a, 2)));
        if (n < 0) throw new ErroAritmetico("o número de tentativas não pode ser negativo");
        limiteContagem(n, "número de tentativas");
        double s = 0;
        for (long i = 0; i <= Math.min(k, n); i++) s += binomialEstat(i, n, p);
        return Math.min(s, 1.0);
    }

    public static double estatistica_poisson(Object... a) {
        long k = inteiroArg(argumento(a, 0));
        double l = real(argumento(a, 1));
        if (l < 0) throw new ErroAritmetico("a média lambda não pode ser negativa");
        limiteContagem(k, "k");
        return poissonEstat(k, l);
    }

    public static double estatistica_poissonAcumulada(Object... a) {
        long k = inteiroArg(argumento(a, 0));
        double l = real(argumento(a, 1));
        if (l < 0) throw new ErroAritmetico("a média lambda não pode ser negativa");
        limiteContagem(k, "k");
        double s = 0;
        for (long i = 0; i <= k; i++) s += poissonEstat(i, l);
        return Math.min(s, 1.0);
    }

    public static Map<Object, Long> estatistica_frequencias(Object... a) {
        Map<Object, Long> d = new LinkedHashMap<>();
        for (Object[] xc : contagensEstat(itensQuaisquer(argumento(a, 0)))) {
            if (xc[0] instanceof Double || xc[0] instanceof Collection<?> || xc[0] instanceof Map<?, ?>) {
                throw new ErroDeTipo("estatística.frequências: " + tipoDe(xc[0]) + " não pode ser chave de dicionário");
            }
            d.put(xc[0], (Long) xc[1]);
        }
        return d;
    }

    @SuppressWarnings("unchecked")
    public static <T> Map<T, Long> estatistica_frequencias(List<T> v) {
        return (Map<T, Long>) (Map<?, ?>) estatistica_frequencias(new Object[] {v});
    }

    public static String estatistica_tabelaDeFrequencias(Object... a) {
        List<Object> v = itensQuaisquer(argumento(a, 0));
        if (v.isEmpty()) throw new ErroAritmetico("estatística.tabelaDeFrequências: a coleção está vazia");
        return tabelaFrequencias(v);
    }

    public static String estatistica_histograma(Object... a) {
        double[] v = dadosEstat(argumento(a, 0), 1, "histograma");
        Object c = argumento(a, 1), l = argumento(a, 2);
        return histogramaEstat(v, c == null ? null : inteiroArg(c), l == null ? 40 : inteiroArg(l));
    }

    // ----- cripto -----------------------------------------------------------------------
    // Resumos, HMAC e PBKDF2 escritos sobre MessageDigest (aceitam chave vazia, como no
    // Gandr), AES-256-GCM do próprio Java e as cifras clássicas letra a letra.

    static Erro erroCripto(String msg) {
        return new Erro(msg);
    }

    static String algoritmoJava(Object nome) {
        if (nome == null) return "SHA-256";
        String n = textoArg(nome).replace("-", "").replace("_", "").toLowerCase(Locale.ROOT);
        return switch (n) {
            case "md5" -> "MD5";
            case "sha1" -> "SHA-1";
            case "sha256" -> "SHA-256";
            case "sha512" -> "SHA-512";
            default -> throw erroCripto("algoritmo de resumo desconhecido: " + aspas(textoArg(nome)));
        };
    }

    static byte[] resumo(String alg, byte[] dados) {
        try {
            return java.security.MessageDigest.getInstance(alg).digest(dados);
        } catch (java.security.NoSuchAlgorithmException e) {
            throw new Erro("o Java desta máquina não tem " + alg, e);
        }
    }

    static byte[] hmacBytes(String alg, byte[] chave, byte[] msg) {
        int bloco = alg.equals("SHA-512") ? 128 : 64;
        byte[] k = chave.length > bloco ? resumo(alg, chave) : chave;
        byte[] ipad = new byte[bloco + msg.length], opad = new byte[bloco];
        for (int i = 0; i < bloco; i++) {
            byte b = i < k.length ? k[i] : 0;
            ipad[i] = (byte) (b ^ 0x36);
            opad[i] = (byte) (b ^ 0x5c);
        }
        System.arraycopy(msg, 0, ipad, bloco, msg.length);
        byte[] interno = resumo(alg, ipad);
        byte[] externo = new byte[bloco + interno.length];
        System.arraycopy(opad, 0, externo, 0, bloco);
        System.arraycopy(interno, 0, externo, bloco, interno.length);
        return resumo(alg, externo);
    }

    static byte[] pbkdf2Bytes(String alg, byte[] senha, byte[] sal, int iteracoes, int tamanho) {
        byte[] r = new byte[tamanho];
        int pos = 0;
        for (int bloco = 1; pos < tamanho; bloco++) {
            byte[] s = new byte[sal.length + 4];
            System.arraycopy(sal, 0, s, 0, sal.length);
            s[sal.length] = (byte) (bloco >>> 24);
            s[sal.length + 1] = (byte) (bloco >>> 16);
            s[sal.length + 2] = (byte) (bloco >>> 8);
            s[sal.length + 3] = (byte) bloco;
            byte[] u = hmacBytes(alg, senha, s), t = u.clone();
            for (int i = 1; i < iteracoes; i++) {
                u = hmacBytes(alg, senha, u);
                for (int j = 0; j < t.length; j++) t[j] ^= u[j];
            }
            int n = Math.min(t.length, tamanho - pos);
            System.arraycopy(t, 0, r, pos, n);
            pos += n;
        }
        return r;
    }

    static byte[] utf8Bytes(Object t) {
        return textoArg(t).getBytes(StandardCharsets.UTF_8);
    }

    static String hexDeBytes(byte[] b) {
        StringBuilder s = new StringBuilder(b.length * 2);
        for (byte x : b) s.append(Character.forDigit((x >> 4) & 15, 16)).append(Character.forDigit(x & 15, 16));
        return s.toString();
    }

    static byte[] bytesDeHex(String t) {
        StringBuilder d = new StringBuilder();
        for (int i = 0; i < t.length(); i++) {
            char c = t.charAt(i);
            if (c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\f') continue;
            if (Character.digit(c, 16) < 0 || c > 'f') return null;
            d.append(c);
        }
        if (d.length() % 2 != 0) return null;
        byte[] r = new byte[d.length() / 2];
        for (int i = 0; i < r.length; i++) {
            r[i] = (byte) (Character.digit(d.charAt(2 * i), 16) << 4 | Character.digit(d.charAt(2 * i + 1), 16));
        }
        return r;
    }

    static byte[] bytesDeBase64(String t) {
        java.io.ByteArrayOutputStream r = new java.io.ByteArrayOutputStream();
        int bits = 0, n = 0;
        boolean fim = false;
        for (int i = 0; i < t.length(); i++) {
            char c = t.charAt(i);
            if (c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\f') continue;
            if (c == '=') {
                fim = true;
                continue;
            }
            if (fim) return null;
            int v;
            if (c >= 'A' && c <= 'Z') v = c - 'A';
            else if (c >= 'a' && c <= 'z') v = c - 'a' + 26;
            else if (c >= '0' && c <= '9') v = c - '0' + 52;
            else if (c == '+' || c == '-') v = 62;
            else if (c == '/' || c == '_') v = 63;
            else return null;
            bits = bits << 6 | v;
            n += 6;
            if (n >= 8) {
                n -= 8;
                r.write((bits >> n) & 0xff);
                bits &= (1 << n) - 1;
            }
        }
        if (n >= 6) return null;
        return r.toByteArray();
    }

    /** Os bytes como texto UTF-8, ou o erro de quando eles não formam um texto. */
    static String textoDeBytes(byte[] b, String oQue) {
        try {
            return StandardCharsets.UTF_8.newDecoder()
                .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT)
                .decode(java.nio.ByteBuffer.wrap(b)).toString();
        } catch (java.nio.charset.CharacterCodingException e) {
            throw erroCripto(oQue + ": os bytes decodificados não formam um texto (UTF-8)");
        }
    }

    static long opcionalInt(Object[] a, int i, long padrao) {
        Object v = argumento(a, i);
        return v == null ? padrao : inteiroArg(v);
    }

    /** A letra sem acento (á vira a, Ç vira C), ou -1 se não for letra. */
    static int letraBase(int c) {
        String s = texto_semAcentos(new String(Character.toChars(c)));
        if (s.length() != 1) return -1;
        char b = s.charAt(0);
        return (b >= 'a' && b <= 'z') || (b >= 'A' && b <= 'Z') ? b : -1;
    }

    static int deslocarLetra(int c, long k) {
        int b = letraBase(c);
        if (b < 0) return c;
        int base = b <= 'Z' ? 'A' : 'a';
        return base + (int) Math.floorMod((b - base) + k, 26L);
    }

    static String cesarTexto(String t, long k) {
        StringBuilder s = new StringBuilder();
        t.codePoints().forEach(c -> s.appendCodePoint(deslocarLetra(c, k)));
        return s.toString();
    }

    static String vigenereTexto(String t, String chave, int sinal) {
        List<Integer> k = new ArrayList<>();
        chave.codePoints().forEach(c -> {
            int b = letraBase(c);
            if (b >= 0) k.add(Character.toLowerCase(b) - 'a');
        });
        if (k.isEmpty()) throw erroCripto("a chave da cifra de Vigenère precisa ter pelo menos uma letra");
        StringBuilder s = new StringBuilder();
        int[] i = {0};
        t.codePoints().forEach(c -> {
            if (letraBase(c) >= 0) {
                s.appendCodePoint(deslocarLetra(c, (long) sinal * k.get(i[0] % k.size())));
                i[0]++;
            } else {
                s.appendCodePoint(c);
            }
        });
        return s.toString();
    }

    static String atbashTexto(String t) {
        StringBuilder s = new StringBuilder();
        t.codePoints().forEach(c -> {
            int b = letraBase(c);
            if (b < 0) {
                s.appendCodePoint(c);
            } else {
                int base = b <= 'Z' ? 'A' : 'a';
                s.appendCodePoint(base + 25 - (b - base));
            }
        });
        return s.toString();
    }

    static Integer[] ordemColunas(String chave) {
        List<String> letras = new ArrayList<>();
        chave.codePoints().filter(c -> !Character.isWhitespace(c))
            .forEach(c -> letras.add(texto_semAcentos(new String(Character.toChars(c)).toLowerCase(Locale.ROOT))));
        if (letras.isEmpty()) throw erroCripto("a chave da transposição não pode ser vazia");
        Integer[] idx = new Integer[letras.size()];
        for (int i = 0; i < idx.length; i++) idx[i] = i;
        Arrays.sort(idx, (x, y) -> compararCodigos(letras.get(x), letras.get(y)));
        return idx;
    }

    static String transporTexto(String t, String chave) {
        Integer[] ordem = ordemColunas(chave);
        int w = ordem.length;
        int[] cs = t.codePoints().toArray();
        StringBuilder s = new StringBuilder();
        for (int col : ordem) {
            for (int i = col; i < cs.length; i += w) s.appendCodePoint(cs[i]);
        }
        return s.toString();
    }

    static String destransporTexto(String t, String chave) {
        Integer[] ordem = ordemColunas(chave);
        int w = ordem.length;
        int[] cs = t.codePoints().toArray();
        int n = cs.length;
        int[] r = new int[n];
        int pos = 0;
        for (int col : ordem) {
            int altura = n / w + (col < n % w ? 1 : 0);
            for (int linha = 0; linha < altura; linha++) r[linha * w + col] = cs[pos++];
        }
        return new String(r, 0, n);
    }

    static byte[] xorBytes(byte[] dados, String chave) {
        byte[] k = chave.getBytes(StandardCharsets.UTF_8);
        if (k.length == 0) throw erroCripto("a chave do XOR não pode ser vazia");
        byte[] r = new byte[dados.length];
        for (int i = 0; i < r.length; i++) r[i] = (byte) (dados[i] ^ k[i % k.length]);
        return r;
    }

    static int temaCripto(Object v) {
        if (v == null) return 0;
        String t = textoArg(v);
        return switch (texto_semAcentos(t.toLowerCase(Locale.ROOT))) {
            case "runico" -> 0;
            case "alquimico" -> 1;
            case "hibrido" -> 2;
            default -> throw erroCripto("tema desconhecido: " + aspas(t));
        };
    }

    static String meninoDoAcre(String t, int tema) {
        StringBuilder s = new StringBuilder();
        t.codePoints().forEach(c -> {
            int m = c < 128 ? Character.toLowerCase(c) : c;
            if (m < 'a' || m > 'z') {
                s.appendCodePoint(c);
                return;
            }
            int i = m - 'a';
            boolean vogal = "aeiou".indexOf(m) >= 0;
            boolean runa = tema == 0 || (tema == 2 && vogal);
            s.appendCodePoint(runa ? 0x16A0 + i : 0x1F701 + i);
        });
        return s.toString();
    }

    static String deMeninoDoAcre(String t) {
        StringBuilder s = new StringBuilder();
        t.codePoints().forEach(c -> {
            if (c >= 0x16A0 && c < 0x16A0 + 26) s.append((char) ('a' + c - 0x16A0));
            else if (c >= 0x1F701 && c < 0x1F701 + 26) s.append((char) ('a' + c - 0x1F701));
            else s.appendCodePoint(c);
        });
        return s.toString();
    }

    // aritmética modular e RSA de brinquedo

    static long mulmod(long a, long b, long m) {
        return BigInteger.valueOf(a).multiply(BigInteger.valueOf(b)).mod(BigInteger.valueOf(m)).longValue();
    }

    static long powmod(long b, long e, long m) {
        if (m == 1) return 0;
        long r = 1;
        b %= m;
        while (e > 0) {
            if ((e & 1) == 1) r = mulmod(r, b, m);
            b = mulmod(b, b, m);
            e >>>= 1;
        }
        return r;
    }

    /** Miller-Rabin com as 12 primeiras bases primas: exato para qualquer número que cabe em int. */
    static boolean millerRabin(long n) {
        if (n < 2) return false;
        long[] bases = {2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37};
        for (long p : bases) {
            if (n % p == 0) return n == p;
        }
        long d = n - 1;
        int s = 0;
        while (d % 2 == 0) {
            d /= 2;
            s++;
        }
        proxima:
        for (long a : bases) {
            long x = powmod(a, d, n);
            if (x == 1 || x == n - 1) continue;
            for (int i = 1; i < s; i++) {
                x = mulmod(x, x, n);
                if (x == n - 1) continue proxima;
            }
            return false;
        }
        return true;
    }

    /** Euclides estendido: (g, x, y) com a*x + b*y = g. */
    static BigInteger[] mdcEstendido(BigInteger a, BigInteger b) {
        BigInteger r0 = a, r1 = b, s0 = BigInteger.ONE, s1 = BigInteger.ZERO, t0 = BigInteger.ZERO, t1 = BigInteger.ONE;
        while (r1.signum() != 0) {
            BigInteger[] qr = r0.divideAndRemainder(r1);
            BigInteger q = qr[0];
            if (qr[1].signum() < 0) q = r1.signum() > 0 ? q.subtract(BigInteger.ONE) : q.add(BigInteger.ONE);
            BigInteger r = r0.subtract(q.multiply(r1));
            r0 = r1;
            r1 = r;
            BigInteger s = s0.subtract(q.multiply(s1));
            s0 = s1;
            s1 = s;
            BigInteger u = t0.subtract(q.multiply(t1));
            t0 = t1;
            t1 = u;
        }
        if (r0.signum() < 0) return new BigInteger[] {r0.negate(), s0.negate(), t0.negate()};
        return new BigInteger[] {r0, s0, t0};
    }

    static long inversoModular(long a, long m) {
        if (m <= 0) throw erroCripto("o módulo precisa ser positivo, mas é " + m);
        BigInteger[] g = mdcEstendido(BigInteger.valueOf(a), BigInteger.valueOf(m));
        if (!g[0].equals(BigInteger.ONE)) {
            throw erroCripto(a + " não tem inverso módulo " + m + ": o mdc dos dois é " + g[0] + ", não 1");
        }
        return g[1].mod(BigInteger.valueOf(m)).longValue();
    }

    static void moduloRsa(long m, long n, String oQue) {
        if (n < 2) throw erroCripto("o módulo n do RSA precisa ser maior que 1, mas é " + n);
        if (m < 0 || m >= n) throw erroCripto(oQue + " precisa estar entre 0 e n - 1 (" + (n - 1) + "), mas é " + m);
    }

    static long rsaExp(long m, long e, long n, String oQue) {
        moduloRsa(m, n, oQue);
        if (e < 0) throw erroCripto("o expoente do RSA não pode ser negativo (" + e + ")");
        return powmod(m, e, n);
    }

    static long aleatorioLong() {
        byte[] b = bytesAleatorios(8);
        long r = 0;
        for (int i = 7; i >= 0; i--) r = r << 8 | (b[i] & 0xff);
        return r;
    }

    static long primoDeBits(int bits) {
        while (true) {
            long p = aleatorioLong() & ((1L << bits) - 1);
            p |= 3L << (bits - 2);
            p |= 1;
            if (millerRabin(p)) return p;
        }
    }

    static int bytesValidos(Object[] a, int i, long padrao) {
        long n = opcionalInt(a, i, padrao);
        if (n < 1 || n > 65_536) throw erroCripto("a quantidade de bytes precisa ficar entre 1 e 65536, mas é " + n);
        return (int) n;
    }

    // AES-256-GCM: chave = SHA-256 da chave; nonce = 12 primeiros
    // bytes do MD5 do iv (ou zeros); saída = texto cifrado seguido da etiqueta, em hexadecimal.

    static byte[] aesGcm(boolean cifrar, byte[] dados, String chave, Object iv) throws Exception {
        byte[] nonce = new byte[12];
        if (iv != null && !textoArg(iv).isEmpty()) {
            System.arraycopy(resumo("MD5", utf8Bytes(iv)), 0, nonce, 0, 12);
        }
        javax.crypto.Cipher c = javax.crypto.Cipher.getInstance("AES/GCM/NoPadding");
        c.init(cifrar ? javax.crypto.Cipher.ENCRYPT_MODE : javax.crypto.Cipher.DECRYPT_MODE,
            new javax.crypto.spec.SecretKeySpec(resumo("SHA-256", chave.getBytes(StandardCharsets.UTF_8)), "AES"),
            new javax.crypto.spec.GCMParameterSpec(128, nonce));
        return c.doFinal(dados);
    }

    public static String cripto_md5(Object... a) {
        return hexDeBytes(resumo("MD5", utf8Bytes(argumento(a, 0))));
    }

    public static String cripto_sha1(Object... a) {
        return hexDeBytes(resumo("SHA-1", utf8Bytes(argumento(a, 0))));
    }

    public static String cripto_sha256(Object... a) {
        return hexDeBytes(resumo("SHA-256", utf8Bytes(argumento(a, 0))));
    }

    public static String cripto_sha512(Object... a) {
        return hexDeBytes(resumo("SHA-512", utf8Bytes(argumento(a, 0))));
    }

    public static String cripto_hash(Object... a) {
        return hexDeBytes(resumo(algoritmoJava(argumento(a, 1)), utf8Bytes(argumento(a, 0))));
    }

    public static String cripto_hmac(Object... a) {
        String alg = algoritmoJava(argumento(a, 2));
        return hexDeBytes(hmacBytes(alg, utf8Bytes(argumento(a, 0)), utf8Bytes(argumento(a, 1))));
    }

    public static String cripto_hmacSha256(Object... a) {
        return hexDeBytes(hmacBytes("SHA-256", utf8Bytes(argumento(a, 1)), utf8Bytes(argumento(a, 0))));
    }

    public static String cripto_hmacSha512(Object... a) {
        return hexDeBytes(hmacBytes("SHA-512", utf8Bytes(argumento(a, 1)), utf8Bytes(argumento(a, 0))));
    }

    public static String cripto_pbkdf2(Object... a) {
        long iter = opcionalInt(a, 2, 100_000), tam = opcionalInt(a, 3, 32);
        if (iter < 1 || iter > 10_000_000) {
            throw erroCripto("as iterações do PBKDF2 precisam ficar entre 1 e 10000000, mas são " + iter);
        }
        if (tam < 1 || tam > 1024) {
            throw erroCripto("o tamanho da chave do PBKDF2 precisa ficar entre 1 e 1024 bytes, mas é " + tam);
        }
        String alg = algoritmoJava(argumento(a, 4));
        return hexDeBytes(pbkdf2Bytes(alg, utf8Bytes(argumento(a, 0)), utf8Bytes(argumento(a, 1)), (int) iter, (int) tam));
    }

    public static String cripto_base64(Object... a) {
        return java.util.Base64.getEncoder().encodeToString(utf8Bytes(argumento(a, 0)));
    }

    public static String cripto_base64Url(Object... a) {
        return java.util.Base64.getUrlEncoder().withoutPadding().encodeToString(utf8Bytes(argumento(a, 0)));
    }

    public static String cripto_deBase64(Object... a) {
        String t = textoArg(argumento(a, 0));
        byte[] b = bytesDeBase64(t);
        if (b == null) throw erroCripto(aspas(t) + " não é Base64 válido");
        return textoDeBytes(b, "deBase64");
    }

    public static String cripto_deBase64Url(Object... a) {
        return cripto_deBase64(a);
    }

    public static String cripto_hex(Object... a) {
        return hexDeBytes(utf8Bytes(argumento(a, 0)));
    }

    public static String cripto_deHex(Object... a) {
        String t = textoArg(argumento(a, 0));
        byte[] b = bytesDeHex(t);
        if (b == null) throw erroCripto(aspas(t) + " não é hexadecimal válido");
        return textoDeBytes(b, "deHex");
    }

    public static String cripto_cesar(Object... a) {
        return cesarTexto(textoArg(argumento(a, 0)), opcionalInt(a, 1, 3));
    }

    public static String cripto_decifrarCesar(Object... a) {
        return cesarTexto(textoArg(argumento(a, 0)), -opcionalInt(a, 1, 3));
    }

    public static String cripto_rot13(Object... a) {
        return cesarTexto(textoArg(argumento(a, 0)), 13);
    }

    public static String cripto_vigenere(Object... a) {
        return vigenereTexto(textoArg(argumento(a, 0)), textoArg(argumento(a, 1)), 1);
    }

    public static String cripto_decifrarVigenere(Object... a) {
        return vigenereTexto(textoArg(argumento(a, 0)), textoArg(argumento(a, 1)), -1);
    }

    public static String cripto_atbash(Object... a) {
        return atbashTexto(textoArg(argumento(a, 0)));
    }

    public static String cripto_transposicao(Object... a) {
        return transporTexto(textoArg(argumento(a, 0)), textoArg(argumento(a, 1)));
    }

    public static String cripto_decifrarTransposicao(Object... a) {
        return destransporTexto(textoArg(argumento(a, 0)), textoArg(argumento(a, 1)));
    }

    public static String cripto_xor(Object... a) {
        return hexDeBytes(xorBytes(utf8Bytes(argumento(a, 0)), textoArg(argumento(a, 1))));
    }

    public static String cripto_deXor(Object... a) {
        String t = textoArg(argumento(a, 0));
        byte[] b = bytesDeHex(t);
        if (b == null) throw erroCripto(aspas(t) + " não é hexadecimal válido");
        return textoDeBytes(xorBytes(b, textoArg(argumento(a, 1))), "deXor");
    }

    public static String cripto_meninoDoAcre(Object... a) {
        return meninoDoAcre(textoArg(argumento(a, 0)), temaCripto(argumento(a, 1)));
    }

    public static String cripto_deMeninoDoAcre(Object... a) {
        temaCripto(argumento(a, 1));
        return deMeninoDoAcre(textoArg(argumento(a, 0)));
    }

    public static String cripto_aes256(Object... a) {
        try {
            return hexDeBytes(aesGcm(true, utf8Bytes(argumento(a, 0)), textoArg(argumento(a, 1)), argumento(a, 2)));
        } catch (Erro e) {
            throw e;
        } catch (Exception e) {
            throw new Erro("o AES do Java falhou: " + e.getMessage(), e);
        }
    }

    public static String cripto_deAes256(Object... a) {
        String chave = textoArg(argumento(a, 1));
        Object iv = argumento(a, 2);
        if (iv != null) textoArg(iv);
        byte[] b = bytesDeHex(textoArg(argumento(a, 0)));
        if (b == null || b.length < 16) return null;
        try {
            byte[] r = aesGcm(false, b, chave, iv);
            return textoDeBytes(r, "deAes256");
        } catch (Erro e) {
            return null;
        } catch (Exception e) {
            return null;
        }
    }

    public static Map<String, Long> cripto_rsaGerarChaves(Object... a) {
        long bits = opcionalInt(a, 0, 32);
        if (bits < 16 || bits > 62) {
            throw erroCripto("o RSA de brinquedo usa n de 16 a 62 bits, mas foram pedidos " + bits);
        }
        int metade = (int) (bits / 2), outra = (int) bits - metade;
        while (true) {
            long p = primoDeBits(metade), q = primoDeBits(outra);
            if (p == q) continue;
            long n = p * q, phi = (p - 1) * (q - 1);
            long e = 0;
            for (long c : new long[] {65537, 257, 17, 5, 3}) {
                if (c < phi && mdcEstendido(BigInteger.valueOf(c), BigInteger.valueOf(phi))[0].equals(BigInteger.ONE)) {
                    e = c;
                    break;
                }
            }
            if (e == 0) continue;
            long d = mdcEstendido(BigInteger.valueOf(e), BigInteger.valueOf(phi))[1].mod(BigInteger.valueOf(phi)).longValue();
            Map<String, Long> r = new LinkedHashMap<>();
            r.put("p", p);
            r.put("q", q);
            r.put("n", n);
            r.put("phi", phi);
            r.put("e", e);
            r.put("d", d);
            return r;
        }
    }

    public static long cripto_rsaCifrar(Object... a) {
        return rsaExp(inteiroArg(argumento(a, 0)), inteiroArg(argumento(a, 1)), inteiroArg(argumento(a, 2)), "o número");
    }

    public static long cripto_rsaDecifrar(Object... a) {
        return cripto_rsaCifrar(a);
    }

    public static long cripto_rsaAssinar(Object... a) {
        return cripto_rsaCifrar(a);
    }

    public static boolean cripto_rsaVerificar(Object... a) {
        long m = inteiroArg(argumento(a, 0)), s = inteiroArg(argumento(a, 1));
        long e = inteiroArg(argumento(a, 2)), n = inteiroArg(argumento(a, 3));
        moduloRsa(m, n, "a mensagem");
        return rsaExp(s, e, n, "a assinatura") == m;
    }

    public static List<Object> cripto_rsaCifrarTexto(Object... a) {
        byte[] t = utf8Bytes(argumento(a, 0));
        long e = inteiroArg(argumento(a, 1)), n = inteiroArg(argumento(a, 2));
        if (n <= 255) throw erroCripto("para cifrar bytes o módulo n precisa ser maior que 255, mas é " + n);
        List<Object> r = new ArrayList<>(t.length);
        for (byte b : t) r.add(rsaExp(b & 0xff, e, n, "o byte"));
        return r;
    }

    public static String cripto_rsaDecifrarTexto(Object... a) {
        List<Object> v = itensQuaisquer(argumento(a, 0));
        long d = inteiroArg(argumento(a, 1)), n = inteiroArg(argumento(a, 2));
        byte[] bytes = new byte[v.size()];
        for (int i = 0; i < bytes.length; i++) {
            if (!(v.get(i) instanceof Long c)) {
                throw new ErroDeTipo("o texto cifrado precisa ter só inteiros, mas recebeu " + tipoDe(v.get(i)));
            }
            long b = rsaExp(c, d, n, "o número cifrado");
            if (b < 0 || b > 255) {
                throw erroCripto("um número decifrado não é um byte: a chave não é a par da que cifrou");
            }
            bytes[i] = (byte) b;
        }
        return textoDeBytes(bytes, "rsaDecifrarTexto");
    }

    public static Tupla3<Long, Long, Long> cripto_mdcEstendido(Object... a) {
        BigInteger[] g = mdcEstendido(BigInteger.valueOf(inteiroArg(argumento(a, 0))),
            BigInteger.valueOf(inteiroArg(argumento(a, 1))));
        for (BigInteger x : g) {
            if (x.bitLength() > 63) throw new ErroAritmetico("estouro: o resultado não cabe em int");
        }
        return new Tupla3<>(g[0].longValue(), g[1].longValue(), g[2].longValue());
    }

    public static long cripto_inversoModular(Object... a) {
        return inversoModular(inteiroArg(argumento(a, 0)), inteiroArg(argumento(a, 1)));
    }

    public static long cripto_potenciaModular(Object... a) {
        long b = inteiroArg(argumento(a, 0)), e = inteiroArg(argumento(a, 1)), m = inteiroArg(argumento(a, 2));
        if (m <= 0) throw erroCripto("o módulo precisa ser positivo, mas é " + m);
        long base = Math.floorMod(b, m);
        if (e < 0) {
            long inv = inversoModular(base, m);
            return powmod(inv, e == Long.MIN_VALUE ? Long.MAX_VALUE : -e, m);
        }
        return powmod(base, e, m);
    }

    public static boolean cripto_ePrimo(Object... a) {
        long n = inteiroArg(argumento(a, 0));
        return n > 1 && millerRabin(n);
    }

    public static long cripto_proximoPrimo(Object... a) {
        long n = Math.max(inteiroArg(argumento(a, 0)), 1);
        if (n == Long.MAX_VALUE) throw new ErroAritmetico("estouro: o próximo primo não cabe em int");
        n++;
        while (!millerRabin(n)) {
            if (n == Long.MAX_VALUE) throw new ErroAritmetico("estouro: o próximo primo não cabe em int");
            n++;
        }
        return n;
    }

    public static List<Object> cripto_bytesAleatorios(Object... a) {
        byte[] b = bytesAleatorios(bytesValidos(a, 0, 16));
        List<Object> r = new ArrayList<>(b.length);
        for (byte x : b) r.add((long) (x & 0xff));
        return r;
    }

    public static String cripto_textoAleatorio(Object... a) {
        return hexDeBytes(bytesAleatorios(bytesValidos(a, 0, 16)));
    }

    public static String cripto_sal(Object... a) {
        return cripto_textoAleatorio(a);
    }

    public static long cripto_inteiroAleatorio(Object... a) {
        long min = inteiroArg(argumento(a, 0)), max = inteiroArg(argumento(a, 1));
        if (min > max) throw erroCripto("o mínimo (" + min + ") não pode ser maior que o máximo (" + max + ")");
        BigInteger faixa = BigInteger.valueOf(max).subtract(BigInteger.valueOf(min)).add(BigInteger.ONE);
        BigInteger total = BigInteger.ONE.shiftLeft(64);
        BigInteger limite = total.divide(faixa).multiply(faixa);
        while (true) {
            BigInteger x = new BigInteger(Long.toUnsignedString(aleatorioLong()));
            if (x.compareTo(limite) < 0) return BigInteger.valueOf(min).add(x.mod(faixa)).longValue();
        }
    }

    public static String cripto_uuid(Object... a) {
        byte[] b = bytesAleatorios(16);
        b[6] = (byte) ((b[6] & 0x0f) | 0x40);
        b[8] = (byte) ((b[8] & 0x3f) | 0x80);
        String h = hexDeBytes(b);
        return h.substring(0, 8) + "-" + h.substring(8, 12) + "-" + h.substring(12, 16) + "-" + h.substring(16, 20)
            + "-" + h.substring(20, 32);
    }

    public static boolean cripto_iguais(Object... a) {
        return java.security.MessageDigest.isEqual(utf8Bytes(argumento(a, 0)), utf8Bytes(argumento(a, 1)));
    }

    // ------------------------------------------------------------------
    // brasil: documentos, CEP, telefone, placa, boleto, moeda, extenso,
    // estados e feriados (o mesmo cálculo de crates/gandr_padrao/src/brasil.rs).
    // ------------------------------------------------------------------

    static final String DICA_DOC = "confira se o valor veio inteiro; para só testar, use a função de validação (como brasil.cpfVálido), que devolve falso em vez de dar erro";

    static Erro erroDoc(String msg) {
        return new Erro(msg);
    }

    static String digitosBr(String t) {
        StringBuilder s = new StringBuilder();
        for (int i = 0; i < t.length(); i++) {
            char c = t.charAt(i);
            if (c >= '0' && c <= '9') s.append(c);
        }
        return s.toString();
    }

    static boolean alfanumAscii(char c) {
        return (c >= '0' && c <= '9') || (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z');
    }

    static boolean maiusculaAscii(char c) {
        return c >= 'A' && c <= 'Z';
    }

    static boolean digitoAscii(char c) {
        return c >= '0' && c <= '9';
    }

    static String alfanumMaiusculo(String t) {
        StringBuilder s = new StringBuilder();
        for (int i = 0; i < t.length(); i++) {
            char c = t.charAt(i);
            if (alfanumAscii(c)) s.append(Character.toUpperCase(c));
        }
        return s.toString();
    }

    static int dBr(char c) {
        return c - '0';
    }

    static boolean todosIguaisBr(String s) {
        for (int i = 1; i < s.length(); i++) if (s.charAt(i) != s.charAt(0)) return false;
        return true;
    }

    static long sortearBr(long n) {
        return Math.floorMod(sorteio.nextLong(), n);
    }

    static String sortearDigitos(int n) {
        StringBuilder s = new StringBuilder();
        for (int i = 0; i < n; i++) s.append((char) ('0' + sortearBr(10)));
        return s.toString();
    }

    static boolean opcionalLogicoBr(Object[] a, int i, boolean padrao) {
        Object v = argumento(a, i);
        if (v == null) return padrao;
        if (v instanceof Boolean b) return b;
        throw new ErroDeTipo("esperava lógico, mas recebeu " + tipoDe(v));
    }

    static String textoBr(Object[] a, int i) {
        return textoArg(argumento(a, i));
    }

    // CPF

    static char cpfDv(String base) {
        int n = base.length() + 1;
        int s = 0;
        for (int i = 0; i < base.length(); i++) s += dBr(base.charAt(i)) * (n - i);
        int r = s * 10 % 11;
        return r == 10 ? '0' : (char) ('0' + r);
    }

    static boolean cpfValidoBr(String t) {
        String c = digitosBr(t);
        return c.length() == 11 && !todosIguaisBr(c) && cpfDv(c.substring(0, 9)) == c.charAt(9)
            && cpfDv(c.substring(0, 10)) == c.charAt(10);
    }

    static String cpfDigitos(String t) {
        String c = digitosBr(t);
        if (c.length() != 11) {
            throw erroDoc("o CPF precisa de 11 dígitos, mas " + aspas(t) + " tem " + c.length());
        }
        return c;
    }

    static String gerarCpfBr() {
        while (true) {
            String b = sortearDigitos(9);
            b += cpfDv(b);
            b += cpfDv(b);
            if (!todosIguaisBr(b)) return b;
        }
    }

    public static boolean brasil_cpfValido(Object... a) {
        return cpfValidoBr(textoBr(a, 0));
    }

    public static String brasil_formatarCpf(Object... a) {
        String c = cpfDigitos(textoBr(a, 0));
        return c.substring(0, 3) + "." + c.substring(3, 6) + "." + c.substring(6, 9) + "-" + c.substring(9);
    }

    public static String brasil_limparCpf(Object... a) {
        return digitosBr(textoBr(a, 0));
    }

    public static String brasil_gerarCpf(Object... a) {
        String c = gerarCpfBr();
        return opcionalLogicoBr(a, 0, false) ? brasil_formatarCpf(c) : c;
    }

    public static String brasil_cpfRegiao(Object... a) {
        String c = cpfDigitos(textoBr(a, 0));
        switch (c.charAt(8)) {
            case '0': return "RS";
            case '1': return "DF, GO, MS, MT, TO";
            case '2': return "AC, AM, AP, PA, RO, RR";
            case '3': return "CE, MA, PI";
            case '4': return "AL, PB, PE, RN";
            case '5': return "BA, SE";
            case '6': return "MG";
            case '7': return "ES, RJ";
            case '8': return "SP";
            default: return "PR, SC";
        }
    }

    // CNPJ (também o alfanumérico)

    static char cnpjDv(String base) {
        int s = 0;
        int n = base.length();
        for (int i = 0; i < n; i++) s += (base.charAt(n - 1 - i) - 48) * (2 + i % 8);
        int r = s % 11;
        return r < 2 ? '0' : (char) ('0' + (11 - r));
    }

    static boolean cnpjValidoBr(String t) {
        String c = alfanumMaiusculo(t);
        return c.length() == 14 && digitoAscii(c.charAt(12)) && digitoAscii(c.charAt(13)) && !todosIguaisBr(c)
            && cnpjDv(c.substring(0, 12)) == c.charAt(12) && cnpjDv(c.substring(0, 13)) == c.charAt(13);
    }

    public static boolean brasil_cnpjValido(Object... a) {
        return cnpjValidoBr(textoBr(a, 0));
    }

    public static String brasil_formatarCnpj(Object... a) {
        String t = textoBr(a, 0);
        String c = alfanumMaiusculo(t);
        if (c.length() != 14) {
            throw erroDoc("o CNPJ precisa de 14 caracteres, mas " + aspas(t) + " tem " + c.length());
        }
        return c.substring(0, 2) + "." + c.substring(2, 5) + "." + c.substring(5, 8) + "/" + c.substring(8, 12) + "-"
            + c.substring(12);
    }

    public static String brasil_limparCnpj(Object... a) {
        return alfanumMaiusculo(textoBr(a, 0));
    }

    public static String brasil_gerarCnpj(Object... a) {
        boolean formatado = opcionalLogicoBr(a, 0, false);
        boolean alfa = opcionalLogicoBr(a, 1, false);
        String simbolos = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        while (true) {
            StringBuilder b = new StringBuilder();
            if (alfa) {
                for (int i = 0; i < 12; i++) b.append(simbolos.charAt((int) sortearBr(simbolos.length())));
            } else {
                b.append(sortearDigitos(8)).append("0001");
            }
            String s = b.toString();
            s += cnpjDv(s);
            s += cnpjDv(s);
            boolean temLetra = false;
            for (int i = 0; i < s.length(); i++) if (maiusculaAscii(s.charAt(i))) temLetra = true;
            if (!todosIguaisBr(s) && (!alfa || temLetra)) return formatado ? brasil_formatarCnpj(s) : s;
        }
    }

    // CNH, PIS, título de eleitor, RENAVAM, passaporte e processo

    static int[] cnhDvs(String b) {
        int s1 = 0;
        for (int i = 0; i < 9; i++) s1 += dBr(b.charAt(i)) * (9 - i);
        int dv1 = s1 % 11;
        int desconto = 0;
        if (dv1 >= 10) {
            dv1 = 0;
            desconto = 2;
        }
        int s2 = 0;
        for (int i = 0; i < 9; i++) s2 += dBr(b.charAt(i)) * (1 + i);
        int x = s2 % 11;
        int dv2 = x >= 10 ? 0 : x - desconto;
        if (dv2 < 0) return null;
        return new int[] {'0' + dv1, '0' + dv2};
    }

    static boolean cnhValidaBr(String t) {
        String c = digitosBr(t);
        if (c.length() != 11 || todosIguaisBr(c)) return false;
        int[] dv = cnhDvs(c);
        return dv != null && dv[0] == c.charAt(9) && dv[1] == c.charAt(10);
    }

    public static boolean brasil_cnhValida(Object... a) {
        return cnhValidaBr(textoBr(a, 0));
    }

    public static String brasil_gerarCnh(Object... a) {
        while (true) {
            String b = sortearDigitos(9);
            int[] dv = cnhDvs(b);
            if (dv == null) continue;
            String s = b + (char) dv[0] + (char) dv[1];
            if (!todosIguaisBr(s)) return s;
        }
    }

    static final int[] PESOS_PIS = {3, 2, 9, 8, 7, 6, 5, 4, 3, 2};

    static char pisDv(String b) {
        int s = 0;
        for (int i = 0; i < 10; i++) s += dBr(b.charAt(i)) * PESOS_PIS[i];
        int r = 11 - s % 11;
        return r >= 10 ? '0' : (char) ('0' + r);
    }

    static boolean pisValidoBr(String t) {
        String c = digitosBr(t);
        return c.length() == 11 && !todosIguaisBr(c) && pisDv(c) == c.charAt(10);
    }

    public static boolean brasil_pisValido(Object... a) {
        return pisValidoBr(textoBr(a, 0));
    }

    static String pisFormatado(String c) {
        return c.substring(0, 3) + "." + c.substring(3, 8) + "." + c.substring(8, 10) + "-" + c.substring(10);
    }

    public static String brasil_formatarPis(Object... a) {
        String t = textoBr(a, 0);
        String c = digitosBr(t);
        if (c.length() != 11) throw erroDoc("o PIS precisa de 11 dígitos, mas " + aspas(t) + " tem " + c.length());
        return pisFormatado(c);
    }

    public static String brasil_gerarPis(Object... a) {
        while (true) {
            String b = sortearDigitos(10);
            String c = b + pisDv(b);
            if (todosIguaisBr(c)) continue;
            return opcionalLogicoBr(a, 0, false) ? pisFormatado(c) : c;
        }
    }

    static final String[] UF_TITULO = {"SP", "MG", "RJ", "RS", "BA", "PR", "CE", "PE", "SC", "GO", "MA", "PB", "PA",
        "ES", "PI", "RN", "AL", "MT", "MS", "DF", "SE", "AM", "RO", "AC", "AP", "RR", "TO", "ZZ"};

    static char regraTitulo(int r, int uf) {
        int v = r == 10 ? 0 : (r == 0 && (uf == 1 || uf == 2) ? 1 : r);
        return (char) ('0' + v);
    }

    static char[] tituloDvs(String b) {
        int uf = dBr(b.charAt(8)) * 10 + dBr(b.charAt(9));
        int s1 = 0;
        for (int i = 0; i < 8; i++) s1 += dBr(b.charAt(i)) * (i + 2);
        char dv1 = regraTitulo(s1 % 11, uf);
        int s2 = dBr(b.charAt(8)) * 7 + dBr(b.charAt(9)) * 8 + dBr(dv1) * 9;
        return new char[] {dv1, regraTitulo(s2 % 11, uf)};
    }

    public static boolean brasil_tituloValido(Object... a) {
        String c = digitosBr(textoBr(a, 0));
        if (c.length() != 12) return false;
        int uf = dBr(c.charAt(8)) * 10 + dBr(c.charAt(9));
        char[] dv = tituloDvs(c);
        return uf >= 1 && uf <= 28 && dv[0] == c.charAt(10) && dv[1] == c.charAt(11);
    }

    public static String brasil_formatarTitulo(Object... a) {
        String t = textoBr(a, 0);
        String c = digitosBr(t);
        if (c.length() != 12) {
            throw erroDoc("o título de eleitor precisa de 12 dígitos, mas " + aspas(t) + " tem " + c.length());
        }
        return c.substring(0, 4) + " " + c.substring(4, 8) + " " + c.substring(8);
    }

    public static String brasil_gerarTitulo(Object... a) {
        long uf;
        if (argumento(a, 0) == null) {
            uf = sortearBr(27) + 1;
        } else {
            String t = textoBr(a, 0).toUpperCase(Locale.ROOT);
            int i = java.util.Arrays.asList(UF_TITULO).indexOf(t);
            if (i < 0) throw new Erro(aspas(t) + " não é a sigla de um estado (ou ZZ, exterior)");
            uf = i + 1;
        }
        String b = sortearDigitos(8) + doisDigitos(uf);
        char[] dv = tituloDvs(b);
        return b + dv[0] + dv[1];
    }

    static char renavamDv(String b) {
        int s = 0;
        for (int i = 0; i < 10; i++) s += dBr(b.charAt(i)) * PESOS_PIS[i];
        int r = s * 10 % 11;
        return (char) ('0' + (r == 10 ? 0 : r));
    }

    public static boolean brasil_renavamValido(Object... a) {
        String c = digitosBr(textoBr(a, 0));
        if (c.length() != 9 && c.length() != 11) return false;
        if (c.length() == 9) c = "00" + c;
        return !todosIguaisBr(c) && renavamDv(c) == c.charAt(10);
    }

    public static String brasil_gerarRenavam(Object... a) {
        while (true) {
            String b = sortearDigitos(10);
            String s = b + renavamDv(b);
            if (!todosIguaisBr(s)) return s;
        }
    }

    public static boolean brasil_passaporteValido(Object... a) {
        String t = textoBr(a, 0);
        StringBuilder s = new StringBuilder();
        t.codePoints().filter(c -> !Character.isWhitespace(c)).forEach(s::appendCodePoint);
        String p = s.toString().toUpperCase(Locale.ROOT);
        if (p.length() != 8) return false;
        for (int i = 0; i < 2; i++) if (!maiusculaAscii(p.charAt(i))) return false;
        for (int i = 2; i < 8; i++) if (!digitoAscii(p.charAt(i))) return false;
        return true;
    }

    static int mod97(String s) {
        int r = 0;
        for (int i = 0; i < s.length(); i++) r = (r * 10 + dBr(s.charAt(i))) % 97;
        return r;
    }

    public static boolean brasil_processoValido(Object... a) {
        String c = digitosBr(textoBr(a, 0));
        if (c.length() != 20) return false;
        return mod97(c.substring(0, 7) + c.substring(9) + c.substring(7, 9)) == 1;
    }

    public static String brasil_formatarProcesso(Object... a) {
        String t = textoBr(a, 0);
        String c = digitosBr(t);
        if (c.length() != 20) {
            throw erroDoc("o número de processo CNJ precisa de 20 dígitos, mas " + aspas(t) + " tem " + c.length());
        }
        return c.substring(0, 7) + "-" + c.substring(7, 9) + "." + c.substring(9, 13) + "." + c.substring(13, 14) + "."
            + c.substring(14, 16) + "." + c.substring(16);
    }

    public static String brasil_gerarProcesso(Object... a) {
        long ano = opcionalInt(a, 0, 2026);
        long j = opcionalInt(a, 1, 8);
        long tr = opcionalInt(a, 2, 19);
        long o = opcionalInt(a, 3, 1);
        if (ano < 0 || ano > 9999 || j < 1 || j > 9 || tr < 0 || tr > 99 || o < 0 || o > 9999) {
            throw new Erro("ano (até 4 dígitos), justiça (1 a 9), tribunal (até 2 dígitos) e origem (até 4 dígitos) fora da faixa");
        }
        String n = sortearDigitos(7);
        String resto = String.format(Locale.ROOT, "%04d%d%02d%04d", ano, j, tr, o);
        String dv = String.format(Locale.ROOT, "%02d", 98 - mod97(n + resto + "00"));
        return n + "-" + dv + "." + resto.substring(0, 4) + "." + resto.substring(4, 5) + "." + resto.substring(5, 7) + "."
            + resto.substring(7);
    }

    // CEP

    static final String[] CEP_UF = {"SP", "RJ", "ES", "MG", "BA", "SE", "PE", "AL", "PB", "RN", "CE", "PI", "MA", "PA",
        "AP", "AM", "RR", "AM", "AC", "DF", "GO", "DF", "GO", "RO", "TO", "MT", "MS", "PR", "SC", "RS"};
    static final int[][] CEP_FAIXA = {{1000, 19999}, {20000, 28999}, {29000, 29999}, {30000, 39999}, {40000, 48999},
        {49000, 49999}, {50000, 56999}, {57000, 57999}, {58000, 58999}, {59000, 59999}, {60000, 63999}, {64000, 64999},
        {65000, 65999}, {66000, 68899}, {68900, 68999}, {69000, 69299}, {69300, 69399}, {69400, 69899}, {69900, 69999},
        {70000, 72799}, {72800, 72999}, {73000, 73699}, {73700, 76799}, {76800, 76999}, {77000, 77999}, {78000, 78899},
        {79000, 79999}, {80000, 87999}, {88000, 89999}, {90000, 99999}};

    static String estadoDoCepBr(String t) {
        String c = digitosBr(t);
        if (c.length() != 8) return null;
        int p = Integer.parseInt(c.substring(0, 5));
        for (int i = 0; i < CEP_UF.length; i++) if (p >= CEP_FAIXA[i][0] && p <= CEP_FAIXA[i][1]) return CEP_UF[i];
        return null;
    }

    static String cepDigitos(String t) {
        String c = digitosBr(t);
        if (c.length() != 8) throw erroDoc("o CEP precisa de 8 dígitos, mas " + aspas(t) + " tem " + c.length());
        return c;
    }

    public static boolean brasil_cepValido(Object... a) {
        return estadoDoCepBr(textoBr(a, 0)) != null;
    }

    public static String brasil_formatarCep(Object... a) {
        String c = cepDigitos(textoBr(a, 0));
        return c.substring(0, 5) + "-" + c.substring(5);
    }

    public static String brasil_limparCep(Object... a) {
        return digitosBr(textoBr(a, 0));
    }

    public static String brasil_gerarCep(Object... a) {
        List<int[]> faixas = new ArrayList<>();
        String uf = argumento(a, 0) == null ? null : estadoOuErro(textoBr(a, 0))[0];
        for (int i = 0; i < CEP_UF.length; i++) if (uf == null || CEP_UF[i].equals(uf)) faixas.add(CEP_FAIXA[i]);
        int[] f = faixas.get((int) sortearBr(faixas.size()));
        long p = f[0] + sortearBr(f[1] - f[0] + 1);
        long s = sortearBr(1000);
        return String.format(Locale.ROOT, "%05d-%03d", p, s);
    }

    public static String brasil_estadoDoCep(Object... a) {
        return estadoDoCepBr(textoBr(a, 0));
    }

    public static List<String> brasil_faixasDeCep(Object... a) {
        String uf = estadoOuErro(textoBr(a, 0))[0];
        List<String> r = new ArrayList<>();
        for (int i = 0; i < CEP_UF.length; i++) {
            if (CEP_UF[i].equals(uf)) {
                r.add(String.format(Locale.ROOT, "%05d-000 a %05d-999", CEP_FAIXA[i][0], CEP_FAIXA[i][1]));
            }
        }
        return r;
    }

    @SuppressWarnings("unchecked")
    public static Map<String, Object> brasil_consultarCep(Object... a) {
        String cep = textoBr(a, 0);
        String c = cepDigitos(cep);
        Resposta r = obterTexto("https://viacep.com.br/ws/" + c + "/json/");
        if (r.estado == 400) return null;
        if (r.estado != 200) throw new Erro("o ViaCEP respondeu com o estado " + r.estado);
        Object v = formatos_lerJson(r.corpo());
        if (v instanceof Map<?, ?> m) {
            if (m.containsKey("erro")) return null;
            return (Map<String, Object>) m;
        }
        throw new Erro("o ViaCEP respondeu com algo que não é um dicionário");
    }

    // telefone e DDD

    static final String[] DDD_UF = {"AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA",
        "PB", "PE", "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO"};
    static final long[][] DDD_LISTA = {{68}, {82}, {92, 97}, {96}, {71, 73, 74, 75, 77}, {85, 88}, {61}, {27, 28},
        {62, 64}, {98, 99}, {31, 32, 33, 34, 35, 37, 38}, {67}, {65, 66}, {91, 93, 94}, {83}, {81, 87}, {86, 89},
        {41, 42, 43, 44, 45, 46}, {21, 22, 24}, {84}, {69}, {95}, {51, 53, 54, 55}, {47, 48, 49}, {79},
        {11, 12, 13, 14, 15, 16, 17, 18, 19}, {63}};

    static String estadoDoDddBr(long ddd) {
        for (int i = 0; i < DDD_UF.length; i++) for (long d : DDD_LISTA[i]) if (d == ddd) return DDD_UF[i];
        return null;
    }

    static String limparTelefoneBr(String t) {
        String c = digitosBr(t);
        if ((c.length() == 12 || c.length() == 13) && c.startsWith("55")) return c.substring(2);
        return c;
    }

    static boolean[] tipoTelefoneBr(String t) {
        String c = limparTelefoneBr(t);
        if (c.length() < 10) return new boolean[] {false, false};
        int ddd = dBr(c.charAt(0)) * 10 + dBr(c.charAt(1));
        if (estadoDoDddBr(ddd) == null) return new boolean[] {false, false};
        char x = c.charAt(2);
        return new boolean[] {c.length() == 10 && x >= '2' && x <= '5', c.length() == 11 && x == '9'};
    }

    static String formatarTelefoneBr(String t) {
        String c = limparTelefoneBr(t);
        if (c.length() == 10) return "(" + c.substring(0, 2) + ") " + c.substring(2, 6) + "-" + c.substring(6);
        if (c.length() == 11) return "(" + c.substring(0, 2) + ") " + c.substring(2, 7) + "-" + c.substring(7);
        throw erroDoc("o telefone precisa de 10 ou 11 dígitos com o DDD, mas " + aspas(t) + " tem " + c.length());
    }

    public static boolean brasil_telefoneValido(Object... a) {
        boolean[] t = tipoTelefoneBr(textoBr(a, 0));
        return t[0] || t[1];
    }

    public static boolean brasil_celularValido(Object... a) {
        return tipoTelefoneBr(textoBr(a, 0))[1];
    }

    public static boolean brasil_fixoValido(Object... a) {
        return tipoTelefoneBr(textoBr(a, 0))[0];
    }

    public static String brasil_formatarTelefone(Object... a) {
        return formatarTelefoneBr(textoBr(a, 0));
    }

    public static String brasil_limparTelefone(Object... a) {
        return limparTelefoneBr(textoBr(a, 0));
    }

    public static String brasil_gerarTelefone(Object... a) {
        boolean celular = opcionalLogicoBr(a, 0, false);
        List<Long> ddds = new ArrayList<>();
        String uf = argumento(a, 1) == null ? null : estadoOuErro(textoBr(a, 1))[0];
        for (int i = 0; i < DDD_UF.length; i++) {
            if (uf == null || DDD_UF[i].equals(uf)) for (long d : DDD_LISTA[i]) ddds.add(d);
        }
        long ddd = ddds.get((int) sortearBr(ddds.size()));
        String numero = celular ? "9" + sortearDigitos(8) : (2 + sortearBr(4)) + sortearDigitos(7);
        return formatarTelefoneBr(ddd + numero);
    }

    public static boolean brasil_dddValido(Object... a) {
        long n = inteiroArg(argumento(a, 0));
        return n >= 0 && n < 100 && estadoDoDddBr(n) != null;
    }

    public static String brasil_estadoDoDdd(Object... a) {
        long n = inteiroArg(argumento(a, 0));
        return n >= 0 && n < 100 ? estadoDoDddBr(n) : null;
    }

    public static List<Long> brasil_ddds(Object... a) {
        String uf = estadoOuErro(textoBr(a, 0))[0];
        List<Long> r = new ArrayList<>();
        for (int i = 0; i < DDD_UF.length; i++) if (DDD_UF[i].equals(uf)) for (long d : DDD_LISTA[i]) r.add(d);
        return r;
    }

    // placa

    static String tipoPlacaBr(String t) {
        String p = alfanumMaiusculo(t);
        if (p.length() != 7) return null;
        for (int i = 0; i < 3; i++) if (!maiusculaAscii(p.charAt(i))) return null;
        if (!digitoAscii(p.charAt(3)) || !digitoAscii(p.charAt(5)) || !digitoAscii(p.charAt(6))) return null;
        if (digitoAscii(p.charAt(4))) return "antiga";
        if (maiusculaAscii(p.charAt(4))) return "mercosul";
        return null;
    }

    static String formatarPlacaBr(String t) {
        String p = alfanumMaiusculo(t);
        String tipo = tipoPlacaBr(p);
        if (tipo == null) throw erroDoc(aspas(t) + " não é uma placa (antiga ABC-1234 ou Mercosul ABC1D23)");
        return tipo.equals("antiga") ? p.substring(0, 3) + "-" + p.substring(3) : p;
    }

    public static boolean brasil_placaValida(Object... a) {
        return tipoPlacaBr(textoBr(a, 0)) != null;
    }

    public static String brasil_tipoDaPlaca(Object... a) {
        return tipoPlacaBr(textoBr(a, 0));
    }

    public static String brasil_formatarPlaca(Object... a) {
        return formatarPlacaBr(textoBr(a, 0));
    }

    public static String brasil_placaParaMercosul(Object... a) {
        String t = textoBr(a, 0);
        String p = alfanumMaiusculo(t);
        String tipo = tipoPlacaBr(t);
        if (tipo == null) return formatarPlacaBr(t);
        if (tipo.equals("antiga")) return p.substring(0, 4) + (char) ('A' + (p.charAt(4) - '0')) + p.substring(5);
        return p;
    }

    public static String brasil_gerarPlaca(Object... a) {
        StringBuilder letras = new StringBuilder();
        for (int i = 0; i < 3; i++) letras.append((char) ('A' + sortearBr(26)));
        String n = sortearDigitos(4);
        if (opcionalLogicoBr(a, 0, false)) {
            char l = (char) ('A' + sortearBr(26));
            return letras + n.substring(0, 1) + l + n.substring(2);
        }
        return letras + "-" + n;
    }

    // boleto

    static char mod10Br(String s) {
        int soma = 0;
        int n = s.length();
        for (int i = 0; i < n; i++) {
            int p = dBr(s.charAt(n - 1 - i)) * (i % 2 == 0 ? 2 : 1);
            soma += p / 10 + p % 10;
        }
        return (char) ('0' + (10 - soma % 10) % 10);
    }

    static char mod11Boleto(String s) {
        int soma = 0;
        int n = s.length();
        for (int i = 0; i < n; i++) soma += dBr(s.charAt(n - 1 - i)) * (2 + i % 8);
        int dv = 11 - soma % 11;
        return (char) ('0' + (dv == 0 || dv >= 10 ? 1 : dv));
    }

    static String codigoDeBarrasBr(String l) {
        return l.substring(0, 4) + l.substring(32, 33) + l.substring(33, 47) + l.substring(4, 9) + l.substring(10, 20)
            + l.substring(21, 31);
    }

    static boolean boletoValidoBr(String t) {
        String l = digitosBr(t);
        if (l.length() != 47) return false;
        if (mod10Br(l.substring(0, 9)) != l.charAt(9) || mod10Br(l.substring(10, 20)) != l.charAt(20)
            || mod10Br(l.substring(21, 31)) != l.charAt(31)) {
            return false;
        }
        String cb = codigoDeBarrasBr(l);
        return mod11Boleto(cb.substring(0, 4) + cb.substring(5)) == l.charAt(32);
    }

    static final long BASE_FATOR = 10_141;
    static final long RECOMECO_FATOR = 20_141;

    static long hojeBrasilia() {
        return Math.floorDiv(System.currentTimeMillis() + BRASILIA * 60_000L, 86_400_000L);
    }

    static Data dataDeDiasBr(long dias) {
        return new Data(dias * 86_400_000L - BRASILIA * 60_000L, BRASILIA);
    }

    public static boolean brasil_boletoValido(Object... a) {
        return boletoValidoBr(textoBr(a, 0));
    }

    public static String brasil_formatarBoleto(Object... a) {
        String t = textoBr(a, 0);
        String l = digitosBr(t);
        if (l.length() != 47) {
            throw erroDoc("a linha digitável do boleto precisa de 47 dígitos, mas " + aspas(t) + " tem " + l.length());
        }
        return l.substring(0, 5) + "." + l.substring(5, 10) + " " + l.substring(10, 15) + "." + l.substring(15, 21) + " "
            + l.substring(21, 26) + "." + l.substring(26, 32) + " " + l.substring(32, 33) + " " + l.substring(33);
    }

    public static Map<String, Object> brasil_infoBoleto(Object... a) {
        String t = textoBr(a, 0);
        if (!boletoValidoBr(t)) throw erroDoc(aspas(t) + " não é uma linha digitável de boleto válida");
        String l = digitosBr(t);
        long fator = Long.parseLong(l.substring(33, 37));
        long centavos = Long.parseLong(l.substring(37, 47));
        Data venc = null;
        if (fator != 0) {
            long hoje = hojeBrasilia();
            long antigo = BASE_FATOR + fator;
            long novo = RECOMECO_FATOR + fator - 1000;
            venc = dataDeDiasBr(fator >= 1000 && Math.abs(novo - hoje) < Math.abs(antigo - hoje) ? novo : antigo);
        }
        Map<String, Object> d = new LinkedHashMap<>();
        d.put("banco", l.substring(0, 3));
        d.put("moeda", l.charAt(3) == '9' ? "real" : "outra");
        d.put("valor", centavos / 100.0);
        d.put("vencimento", venc);
        d.put("códigoDeBarras", codigoDeBarrasBr(l));
        return d;
    }

    public static String brasil_gerarBoleto(Object... a) {
        long centavos = 0;
        if (argumento(a, 0) != null) {
            double v = real(argumento(a, 0));
            if (!(v >= 0.0 && v < 1e8)) throw new Erro("o valor do boleto vai de 0 a 99.999.999,99");
            centavos = Math.round(v * 100.0);
        }
        long banco = opcionalInt(a, 1, 1);
        if (banco < 0 || banco > 999) throw new Erro("o código do banco tem até 3 dígitos");
        long fator = 0;
        if (argumento(a, 2) != null) {
            long dias = diasArgBr(a, 2);
            fator = dias >= RECOMECO_FATOR ? dias - RECOMECO_FATOR + 1000 : dias - BASE_FATOR;
            if (fator < 1 || fator > 9999) throw new Erro("o vencimento do boleto precisa ser depois de 7/10/1997");
        }
        String livre = sortearDigitos(25);
        String fim = String.format(Locale.ROOT, "%04d%010d", fator, centavos);
        String semDv = String.format(Locale.ROOT, "%03d9", banco) + fim + livre;
        char dv = mod11Boleto(semDv);
        String c1 = String.format(Locale.ROOT, "%03d9", banco) + livre.substring(0, 5);
        String c2 = livre.substring(5, 15);
        String c3 = livre.substring(15);
        return c1 + mod10Br(c1) + c2 + mod10Br(c2) + c3 + mod10Br(c3) + dv + fim;
    }

    // e-mail e moeda

    static boolean emailValidoBr(String t) {
        int arroba = t.indexOf('@');
        if (arroba < 0) return false;
        String nome = t.substring(0, arroba);
        String dominio = t.substring(arroba + 1);
        boolean nomeOk = !nome.isEmpty() && nome.getBytes(StandardCharsets.UTF_8).length <= 64 && !nome.startsWith(".")
            && !nome.endsWith(".") && !nome.contains("..");
        for (int i = 0; nomeOk && i < nome.length(); i++) {
            char c = nome.charAt(i);
            if (!alfanumAscii(c) && "._%+-".indexOf(c) < 0) nomeOk = false;
        }
        String[] partes = dominio.split("\\.", -1);
        boolean dominioOk = partes.length >= 2;
        for (String p : partes) {
            if (!dominioOk) break;
            if (p.isEmpty() || p.startsWith("-") || p.endsWith("-")) dominioOk = false;
            for (int i = 0; dominioOk && i < p.length(); i++) {
                char c = p.charAt(i);
                if (!alfanumAscii(c) && c != '-') dominioOk = false;
            }
        }
        if (dominioOk) {
            String tld = partes[partes.length - 1];
            if (tld.length() < 2) dominioOk = false;
            for (int i = 0; dominioOk && i < tld.length(); i++) {
                char c = tld.charAt(i);
                if (!((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z'))) dominioOk = false;
            }
        }
        return nomeOk && dominioOk;
    }

    public static boolean brasil_emailValido(Object... a) {
        return emailValidoBr(textoBr(a, 0).strip());
    }

    public static String brasil_moeda(Object... a) {
        String s = reaisBr(real(argumento(a, 0)), 2);
        return s.startsWith("-") ? "-R$ " + s.substring(1) : "R$ " + s;
    }

    public static double brasil_lerMoeda(Object... a) {
        String t = textoBr(a, 0);
        boolean neg = t.contains("-");
        StringBuilder b = new StringBuilder();
        for (int i = 0; i < t.length(); i++) {
            char c = t.charAt(i);
            if (digitoAscii(c) || c == ',' || c == '.') b.append(c);
        }
        String limpo = b.toString();
        if (limpo.contains(",")) {
            limpo = limpo.replace(".", "").replace(',', '.');
        } else {
            int p = limpo.lastIndexOf('.');
            boolean umPonto = p >= 0 && limpo.indexOf('.') == p;
            if (!(umPonto && limpo.length() - p - 1 <= 2)) limpo = limpo.replace(".", "");
        }
        boolean temDigito = false;
        for (int i = 0; i < limpo.length(); i++) if (digitoAscii(limpo.charAt(i))) temDigito = true;
        if (!temDigito || limpo.indexOf('.') != limpo.lastIndexOf('.')) {
            throw new Erro("não consegui ler o valor em reais " + aspas(t));
        }
        double v = Double.parseDouble(limpo);
        return neg ? -v : v;
    }

    // por extenso

    static final String[] UNIDADES_BR = {"zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito",
        "nove", "dez", "onze", "doze", "treze", "quatorze", "quinze", "dezesseis", "dezessete", "dezoito", "dezenove"};
    static final String[] DEZENAS_BR = {"", "", "vinte", "trinta", "quarenta", "cinquenta", "sessenta", "setenta",
        "oitenta", "noventa"};
    static final String[] CENTENAS_BR = {"", "cento", "duzentos", "trezentos", "quatrocentos", "quinhentos",
        "seiscentos", "setecentos", "oitocentos", "novecentos"};

    static String femininoPalavra(String p) {
        if (p.equals("um")) return "uma";
        if (p.equals("dois")) return "duas";
        if (p.endsWith("entos")) return p.substring(0, p.length() - 2) + "as";
        return p;
    }

    static String grupoBr(int n, boolean feminino) {
        if (n == 100) return "cem";
        List<String> partes = new ArrayList<>();
        int c = n / 100;
        int r = n % 100;
        if (c > 0) partes.add(CENTENAS_BR[c]);
        if (r > 0) {
            if (r < 20) {
                partes.add(UNIDADES_BR[r]);
            } else {
                partes.add(DEZENAS_BR[r / 10]);
                if (r % 10 > 0) partes.add(UNIDADES_BR[r % 10]);
            }
        }
        if (feminino) partes.replaceAll(Gandr::femininoPalavra);
        return String.join(" e ", partes);
    }

    /** O número por extenso; `n` é lido sem sinal (vai até 18.446.744.073.709.551.615). */
    static String cardinalBr(long n, boolean feminino) {
        if (n == 0) return "zero";
        String[][] escalas = {{"", ""}, {"mil", "mil"}, {"milhão", "milhões"}, {"bilhão", "bilhões"},
            {"trilhão", "trilhões"}, {"quatrilhão", "quatrilhões"}};
        List<Integer> grupos = new ArrayList<>();
        long m = n;
        while (m != 0) {
            grupos.add((int) Long.remainderUnsigned(m, 1000));
            m = Long.divideUnsigned(m, 1000);
        }
        List<String> textos = new ArrayList<>();
        List<Integer> valores = new ArrayList<>();
        for (int i = grupos.size() - 1; i >= 0; i--) {
            int g = grupos.get(i);
            if (g == 0) continue;
            boolean fem = feminino && i <= 1;
            String t;
            if (i == 0) {
                t = grupoBr(g, fem);
            } else if (i == 1) {
                t = g == 1 ? "mil" : grupoBr(g, fem) + " mil";
            } else if (i < escalas.length) {
                t = grupoBr(g, false) + " " + (g == 1 ? escalas[i][0] : escalas[i][1]);
            } else {
                t = grupoBr(g, false) + " " + (g == 1 ? "quintilhão" : "quintilhões");
            }
            textos.add(t);
            valores.add(g);
        }
        StringBuilder s = new StringBuilder();
        int total = textos.size();
        for (int i = 0; i < total; i++) {
            int g = valores.get(i);
            if (i > 0) s.append(i == total - 1 && (g < 100 || g % 100 == 0) ? " e " : " ");
            s.append(textos.get(i));
        }
        return s.toString();
    }

    static boolean femininoBr(Object[] a, int i) {
        if (argumento(a, i) == null) return false;
        String g = textoBr(a, i).toLowerCase(Locale.ROOT);
        switch (g) {
            case "f":
            case "feminino":
                return true;
            case "m":
            case "masculino":
                return false;
            default:
                throw new Erro("gênero desconhecido: " + aspas(g));
        }
    }

    static String tirarZerosEsquerda(String f) {
        int i = 0;
        while (i < f.length() && f.charAt(i) == '0') i++;
        return f.substring(i);
    }

    public static String brasil_porExtenso(Object... a) {
        Object v = argumento(a, 0);
        boolean fem = femininoBr(a, 1);
        if (v instanceof Long n) {
            String c = cardinalBr(Math.abs(n), fem);
            return n < 0 ? "menos " + c : c;
        }
        if (v instanceof Integer n) return brasil_porExtenso((long) n, argumento(a, 1));
        if (v instanceof Double x) {
            if (x.isInfinite() || x.isNaN()) throw new Erro("número infinito não tem extenso");
            String t = texto(Math.abs(x));
            int p = t.indexOf('.');
            String i = p < 0 ? t : t.substring(0, p);
            String f = p < 0 ? "" : t.substring(p + 1);
            long inteiro;
            try {
                if (i.isEmpty() || !i.chars().allMatch(ch -> ch >= '0' && ch <= '9')) throw new NumberFormatException();
                inteiro = Long.parseUnsignedLong(i);
            } catch (NumberFormatException e) {
                throw new Erro(t + " é grande demais para escrever por extenso");
            }
            StringBuilder s = new StringBuilder(cardinalBr(inteiro, fem));
            if (!f.isEmpty() && !f.equals("0")) {
                String resto = tirarZerosEsquerda(f);
                int zeros = f.length() - resto.length();
                s.append(" vírgula");
                for (int k = 0; k < zeros; k++) s.append(" zero");
                try {
                    long r = Long.parseUnsignedLong(resto);
                    s.append(' ').append(cardinalBr(r, false));
                } catch (NumberFormatException e) {
                    // como no Gandr: sem a parte decimal se ela não couber
                }
            }
            return x < 0.0 ? "menos " + s : s.toString();
        }
        throw new ErroDeTipo("esperava um número, mas recebeu " + tipoDe(v));
    }

    public static String brasil_moedaPorExtenso(Object... a) {
        double x = real(argumento(a, 0));
        if (Double.isInfinite(x) || Double.isNaN(x) || Math.abs(x) >= 1e15) {
            throw new Erro("valor grande demais para escrever por extenso");
        }
        long total = Math.round(arredondar(Math.abs(x), 2L) * 100.0);
        long reais = total / 100;
        long centavos = total % 100;
        List<String> partes = new ArrayList<>();
        if (reais > 0) {
            String de = reais % 1_000_000 == 0 ? " de" : "";
            partes.add(cardinalBr(reais, false) + de + " " + (reais == 1 ? "real" : "reais"));
        }
        if (centavos > 0) partes.add(cardinalBr(centavos, false) + " " + (centavos == 1 ? "centavo" : "centavos"));
        String s = partes.isEmpty() ? "zero reais" : String.join(" e ", partes);
        return x < 0.0 && total > 0 ? "menos " + s : s;
    }

    public static String brasil_ordinal(Object... a) {
        long n = inteiroArg(argumento(a, 0));
        boolean fem = femininoBr(a, 1);
        if (n < 1 || n > 9999) throw new Erro("o ordinal por extenso vai de 1 a 9999, mas recebeu " + n);
        String[] u = {"", "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo", "nono"};
        String[] d = {"", "décimo", "vigésimo", "trigésimo", "quadragésimo", "quinquagésimo", "sexagésimo",
            "septuagésimo", "octogésimo", "nonagésimo"};
        String[] c = {"", "centésimo", "ducentésimo", "trecentésimo", "quadringentésimo", "quingentésimo",
            "sexcentésimo", "septingentésimo", "octingentésimo", "nongentésimo"};
        List<String> partes = new ArrayList<>();
        long m = n / 1000;
        if (m == 1) partes.add("milésimo");
        else if (m > 1) partes.add(u[(int) m] + " milésimo");
        if ((n / 100) % 10 > 0) partes.add(c[(int) ((n / 100) % 10)]);
        if ((n / 10) % 10 > 0) partes.add(d[(int) ((n / 10) % 10)]);
        if (n % 10 > 0) partes.add(u[(int) (n % 10)]);
        String s = String.join(" ", partes);
        if (!fem) return s;
        String[] ps = s.split(" ", -1);
        for (int i = 0; i < ps.length; i++) {
            String p = ps[i];
            if (p.endsWith("imo") || p.endsWith("eiro") || p.endsWith("undo") || p.endsWith("arto") || p.endsWith("into")
                || p.endsWith("exto") || p.endsWith("avo") || p.endsWith("ono")) {
                ps[i] = p.substring(0, p.length() - 1) + "a";
            }
        }
        return String.join(" ", ps);
    }

    public static String brasil_capitalizar(Object... a) {
        String[] ps = textoBr(a, 0).split(" ", -1);
        List<String> particulas = List.of("de", "da", "do", "das", "dos", "e");
        for (int i = 0; i < ps.length; i++) {
            String m = ps[i].toLowerCase(Locale.ROOT);
            if (i > 0 && particulas.contains(m)) {
                ps[i] = m;
            } else if (m.isEmpty()) {
                ps[i] = "";
            } else {
                int cp = m.codePointAt(0);
                ps[i] = new String(Character.toChars(cp)).toUpperCase(Locale.ROOT) + m.substring(Character.charCount(cp));
            }
        }
        return String.join(" ", ps);
    }

    // estados e regiões

    static final String[][] ESTADOS_BR = {
        {"AC", "Acre", "Rio Branco", "Norte", "12"}, {"AL", "Alagoas", "Maceió", "Nordeste", "27"},
        {"AM", "Amazonas", "Manaus", "Norte", "13"}, {"AP", "Amapá", "Macapá", "Norte", "16"},
        {"BA", "Bahia", "Salvador", "Nordeste", "29"}, {"CE", "Ceará", "Fortaleza", "Nordeste", "23"},
        {"DF", "Distrito Federal", "Brasília", "Centro-Oeste", "53"},
        {"ES", "Espírito Santo", "Vitória", "Sudeste", "32"}, {"GO", "Goiás", "Goiânia", "Centro-Oeste", "52"},
        {"MA", "Maranhão", "São Luís", "Nordeste", "21"}, {"MG", "Minas Gerais", "Belo Horizonte", "Sudeste", "31"},
        {"MS", "Mato Grosso do Sul", "Campo Grande", "Centro-Oeste", "50"},
        {"MT", "Mato Grosso", "Cuiabá", "Centro-Oeste", "51"}, {"PA", "Pará", "Belém", "Norte", "15"},
        {"PB", "Paraíba", "João Pessoa", "Nordeste", "25"}, {"PE", "Pernambuco", "Recife", "Nordeste", "26"},
        {"PI", "Piauí", "Teresina", "Nordeste", "22"}, {"PR", "Paraná", "Curitiba", "Sul", "41"},
        {"RJ", "Rio de Janeiro", "Rio de Janeiro", "Sudeste", "33"},
        {"RN", "Rio Grande do Norte", "Natal", "Nordeste", "24"}, {"RO", "Rondônia", "Porto Velho", "Norte", "11"},
        {"RR", "Roraima", "Boa Vista", "Norte", "14"}, {"RS", "Rio Grande do Sul", "Porto Alegre", "Sul", "43"},
        {"SC", "Santa Catarina", "Florianópolis", "Sul", "42"}, {"SE", "Sergipe", "Aracaju", "Nordeste", "28"},
        {"SP", "São Paulo", "São Paulo", "Sudeste", "35"}, {"TO", "Tocantins", "Palmas", "Norte", "17"}};

    static final String[] REGIOES_BR = {"Norte", "Nordeste", "Centro-Oeste", "Sudeste", "Sul"};

    static String[] acharEstado(String t) {
        String alvo = texto_semAcentos(t.strip()).toLowerCase(Locale.ROOT);
        for (String[] e : ESTADOS_BR) {
            if (e[0].toLowerCase(Locale.ROOT).equals(alvo) || texto_semAcentos(e[1]).toLowerCase(Locale.ROOT).equals(alvo)) {
                return e;
            }
        }
        return null;
    }

    static String[] estadoOuErro(String t) {
        String[] e = acharEstado(t);
        if (e == null) throw new Erro(aspas(t) + " não é a sigla nem o nome de um estado");
        return e;
    }

    static Map<String, Object> dicEstado(String[] e) {
        Map<String, Object> d = new LinkedHashMap<>();
        d.put("sigla", e[0]);
        d.put("nome", e[1]);
        d.put("capital", e[2]);
        d.put("região", e[3]);
        d.put("código", Long.parseLong(e[4]));
        return d;
    }

    public static List<Map<String, Object>> brasil_estados(Object... a) {
        List<Map<String, Object>> r = new ArrayList<>();
        for (String[] e : ESTADOS_BR) r.add(dicEstado(e));
        return r;
    }

    public static Map<String, Object> brasil_estado(Object... a) {
        String[] e = acharEstado(textoBr(a, 0));
        return e == null ? null : dicEstado(e);
    }

    public static List<String> brasil_siglas(Object... a) {
        List<String> r = new ArrayList<>();
        for (String[] e : ESTADOS_BR) r.add(e[0]);
        return r;
    }

    public static List<String> brasil_regioes(Object... a) {
        return new ArrayList<>(List.of(REGIOES_BR));
    }

    public static List<String> brasil_estadosDaRegiao(Object... a) {
        String r = textoBr(a, 0);
        String alvo = texto_semAcentos(r.toLowerCase(Locale.ROOT)).replace(' ', '-');
        String regiao = null;
        for (String x : REGIOES_BR) if (texto_semAcentos(x.toLowerCase(Locale.ROOT)).equals(alvo)) regiao = x;
        if (regiao == null) throw new Erro(aspas(r) + " não é uma região do Brasil");
        List<String> l = new ArrayList<>();
        for (String[] e : ESTADOS_BR) if (e[3].equals(regiao)) l.add(e[0]);
        return l;
    }

    public static String brasil_capital(Object... a) {
        return estadoOuErro(textoBr(a, 0))[2];
    }

    public static List<String> brasil_municipios(Object... a) {
        String[] e = estadoOuErro(textoBr(a, 0));
        Resposta r = obterTexto("https://servicodados.ibge.gov.br/api/v1/localidades/estados/" + e[0] + "/municipios");
        if (r.estado != 200) throw new Erro("o serviço do IBGE respondeu com o estado " + r.estado);
        List<String> nomes = new ArrayList<>();
        if (formatos_lerJson(r.corpo()) instanceof List<?> l) {
            for (Object m : l) {
                if (m instanceof Map<?, ?> d && d.get("nome") != null) nomes.add(String.valueOf(d.get("nome")));
            }
        }
        return nomes;
    }

    // datas, Páscoa, feriados e dias úteis (dias contados desde 1/1/1970, em Brasília)

    static Long lerTextoDataBr(String t) {
        String[] partes = t.strip().split("[/-]", -1);
        if (partes.length != 3) return null;
        long[] n = new long[3];
        try {
            for (int i = 0; i < 3; i++) n[i] = Long.parseLong(partes[i].strip());
        } catch (NumberFormatException e) {
            return null;
        }
        long ano, mes, dia;
        if (partes[0].length() == 4) {
            ano = n[0];
            mes = n[1];
            dia = n[2];
        } else {
            ano = n[2];
            mes = n[1];
            dia = n[0];
        }
        if (mes < 1 || mes > 12 || dia < 1 || dia > diasNoMes(ano, mes)) return null;
        return diasDeData(ano, mes, dia);
    }

    static long diasArgBr(Object[] a, int i) {
        Object v = argumento(a, i);
        if (v instanceof String t) {
            Long d = lerTextoDataBr(t);
            if (d == null) throw new ErroDeConversao("não consegui ler a data " + aspas(t));
            return d;
        }
        if (v instanceof Data dt) return Math.floorDiv(dt.ms + dt.fuso * 60_000L, 86_400_000L);
        if (v == null) throw new ErroDeTipo("faltou a data");
        throw new ErroDeTipo("esperava uma data (do módulo tempo) ou um texto como \"25/12/2026\", mas recebeu " + tipoDe(v));
    }

    static long pascoaBr(long ano) {
        long a = ano % 19, b = ano / 100, c = ano % 100, d = b / 4, e = b % 4, f = (b + 8) / 25;
        long g = (b - f + 1) / 3;
        long h = (19 * a + b - d - g + 15) % 30;
        long i = c / 4, k = c % 4;
        long l = (32 + 2 * e + 2 * i - h - k) % 7;
        long m = (a + 11 * h + 22 * l) / 451;
        long mes = (h + l - 7 * m + 114) / 31;
        long dia = (h + l - 7 * m + 114) % 31 + 1;
        return diasDeData(ano, mes, dia);
    }

    static void anoValidoBr(long ano) {
        if (ano < 1583 || ano > 9999) {
            throw new Erro("o calendário gregoriano dos feriados vale de 1583 a 9999, mas o ano é " + ano);
        }
    }

    record FeriadoBr(long dias, String nome, boolean facultativo) {}

    static List<FeriadoBr> feriadosBr(long ano) {
        long p = pascoaBr(ano);
        List<FeriadoBr> v = new ArrayList<>(List.of(
            new FeriadoBr(diasDeData(ano, 1, 1), "Confraternização Universal", false),
            new FeriadoBr(p - 48, "Carnaval", true),
            new FeriadoBr(p - 47, "Carnaval", true),
            new FeriadoBr(p - 2, "Sexta-feira Santa", false),
            new FeriadoBr(p, "Páscoa", false),
            new FeriadoBr(diasDeData(ano, 4, 21), "Tiradentes", false),
            new FeriadoBr(diasDeData(ano, 5, 1), "Dia do Trabalho", false),
            new FeriadoBr(p + 60, "Corpus Christi", true),
            new FeriadoBr(diasDeData(ano, 9, 7), "Independência do Brasil", false),
            new FeriadoBr(diasDeData(ano, 11, 2), "Finados", false),
            new FeriadoBr(diasDeData(ano, 11, 15), "Proclamação da República", false),
            new FeriadoBr(diasDeData(ano, 12, 25), "Natal", false)));
        if (ano >= 1980) v.add(new FeriadoBr(diasDeData(ano, 10, 12), "Nossa Senhora Aparecida", false));
        if (ano >= 2024) {
            v.add(new FeriadoBr(diasDeData(ano, 11, 20), "Dia Nacional de Zumbi e da Consciência Negra", false));
        }
        v.sort(java.util.Comparator.comparingLong(FeriadoBr::dias));
        return v;
    }

    static String feriadoEmBr(long dias) {
        long ano = dataDeDias(dias)[0];
        if (ano < 1583 || ano > 9999) return null;
        for (FeriadoBr f : feriadosBr(ano)) if (f.dias() == dias) return f.nome();
        return null;
    }

    static boolean diaUtilBr(long dias) {
        long semana = Math.floorMod(dias + 4, 7L);
        return semana != 0 && semana != 6 && feriadoEmBr(dias) == null;
    }

    public static Data brasil_pascoa(Object... a) {
        long ano = inteiroArg(argumento(a, 0));
        anoValidoBr(ano);
        return dataDeDiasBr(pascoaBr(ano));
    }

    public static List<Map<String, Object>> brasil_feriados(Object... a) {
        long ano = inteiroArg(argumento(a, 0));
        anoValidoBr(ano);
        boolean facultativos = opcionalLogicoBr(a, 1, true);
        List<Map<String, Object>> r = new ArrayList<>();
        for (FeriadoBr f : feriadosBr(ano)) {
            if (!facultativos && f.facultativo()) continue;
            Map<String, Object> d = new LinkedHashMap<>();
            d.put("data", dataDeDiasBr(f.dias()));
            d.put("nome", f.nome());
            d.put("tipo", f.facultativo() ? "facultativo" : "feriado");
            r.add(d);
        }
        return r;
    }

    public static boolean brasil_eFeriado(Object... a) {
        return feriadoEmBr(diasArgBr(a, 0)) != null;
    }

    public static String brasil_nomeDoFeriado(Object... a) {
        return feriadoEmBr(diasArgBr(a, 0));
    }

    public static boolean brasil_eDiaUtil(Object... a) {
        return diaUtilBr(diasArgBr(a, 0));
    }

    public static long brasil_diasUteis(Object... a) {
        long x = diasArgBr(a, 0);
        long y = diasArgBr(a, 1);
        if (Math.abs(y - x) > 3_660_000) {
            throw new Erro("o intervalo entre as datas é grande demais (mais de 10 mil anos)");
        }
        long ini = Math.min(x, y), fim = Math.max(x, y), n = 0;
        for (long d = ini; d <= fim; d++) if (diaUtilBr(d)) n++;
        return x <= y ? n : -n;
    }

    public static Data brasil_somarDiasUteis(Object... a) {
        long dias = diasArgBr(a, 0);
        long n = inteiroArg(argumento(a, 1));
        if (Math.abs(n) > 2_600_000) throw new Erro("quantidade de dias úteis grande demais");
        long passo = Long.signum(n);
        long falta = Math.abs(n);
        while (falta > 0) {
            dias += passo;
            if (diaUtilBr(dias)) falta--;
        }
        return dataDeDiasBr(dias);
    }

    public static Data brasil_proximoDiaUtil(Object... a) {
        long dias = diasArgBr(a, 0);
        while (!diaUtilBr(dias)) dias++;
        return dataDeDiasBr(dias);
    }

    // ----- testes: teste, grupo, ganchos e afirmações (seção 13) ---------------------
    // O programa traduzido roda como `gandr executar`: um `teste` no topo roda na
    // hora, um `grupo` no topo roda inteiro ao terminar, e o resultado aparece na
    // saída (`✓ nome`, `✗ nome` e a mensagem da falha).

    private static final class TesteDecl {
        final String nome;
        final Object corpo;
        final Object[] args;
        final int modo; // 0 normal, 1 pular, 2 apenas
        final String falha;

        TesteDecl(String nome, Object corpo, Object[] args, int modo, String falha) {
            this.nome = nome;
            this.corpo = corpo;
            this.args = args;
            this.modo = modo;
            this.falha = falha;
        }
    }

    private static final class GrupoDecl {
        final String nome;
        final List<Object> itens = new ArrayList<>();
        final List<Object> antesTodos = new ArrayList<>();
        final List<Object> depoisTodos = new ArrayList<>();
        final List<Object> antesCada = new ArrayList<>();
        final List<Object> depoisCada = new ArrayList<>();

        GrupoDecl(String nome) {
            this.nome = nome;
        }
    }

    private static final class ExecucaoTestes {
        final List<String> caminho = new ArrayList<>();
        final List<List<Object>[]> cada = new ArrayList<>();
        boolean foco;
    }

    /** Uma falha de teste já descrita: o código do erro e a mensagem. */
    private record FalhaTeste(String codigo, String mensagem) {
    }

    private static final List<GrupoDecl> PILHA_TESTES = new ArrayList<>();
    private static GrupoDecl TOPO_TESTES = new GrupoDecl("");
    /** 0 passou, 1 falhou, 2 pulado. */
    private static final List<Integer> RESULTADOS_TESTES = new ArrayList<>();
    private static int RECUO_TESTES = 0;

    /** O código de erro do Gandr para uma exceção do Java. */
    private static String codigoDoErro(Throwable t) {
        Class<?> c = t.getClass();
        if (t instanceof ErroDeAssercao) return "E3040";
        if (c == ErroDeIndice.class || t instanceof IndexOutOfBoundsException) return "E3007";
        if (c == ErroDeChave.class) return "E3008";
        if (c == ErroDeNulo.class || t instanceof NullPointerException) return "E3010";
        if (c == ErroDeTipo.class || t instanceof ClassCastException) return "E3011";
        if (c == ErroDeConversao.class || t instanceof NumberFormatException) return "E3003";
        if (c == ErroDeArquivo.class) return "E3060";
        if (t instanceof StackOverflowError) return "E3020";
        if (c == ErroAritmetico.class || t instanceof ArithmeticException) {
            String m = String.valueOf(mensagem(t));
            if (m.startsWith("estouro")) return "E3001";
            if (m.startsWith("divisão por zero")) return "E3002";
            if (m.startsWith("expoente negativo")) return "E3004";
            if (m.startsWith("passo zero")) return "E3006";
            return "E3012";
        }
        return "E3050";
    }

    /** A mensagem do erro como o Gandr mostra: a do erro da biblioteca, ou `Classe: mensagem`. */
    private static String mensagemDoErroTeste(Throwable t) {
        if (codigoDoErro(t).equals("E3050")) return t instanceof Erro ? t.toString() : "Erro: " + t.getMessage();
        if (t instanceof Erro e) return e.mensagem;
        if (t instanceof StackOverflowError) return "estouro de pilha: recursão profunda demais";
        if (t instanceof NullPointerException) return "o valor é nulo";
        return String.valueOf(mensagem(t));
    }

    private static FalhaTeste falhaDe(Throwable t) {
        return new FalhaTeste(codigoDoErro(t), mensagemDoErroTeste(t));
    }

    private static String textoDaFalha(FalhaTeste f) {
        if (f.codigo().equals("E3040") || f.codigo().equals("E3074")) return f.mensagem();
        return "erro inesperado " + f.codigo() + ": " + f.mensagem();
    }

    /** Roda uma função do programa e devolve o erro que ela lançou (ou nulo). */
    private static FalhaTeste rodarTeste(Object f, Object... args) {
        try {
            chamarValor(f, args);
            return null;
        } catch (RuntimeException | StackOverflowError e) {
            return falhaDe(e);
        }
    }

    private static void escreverLinhaTeste(String texto) {
        StringBuilder s = new StringBuilder();
        texto.lines().forEach(l -> s.append("  ".repeat(RECUO_TESTES)).append(l).append('\n'));
        System.out.print(s);
        System.out.flush();
    }

    private static boolean temApenas(GrupoDecl g) {
        for (Object i : g.itens) {
            if (i instanceof TesteDecl t && t.modo == 2) return true;
            if (i instanceof GrupoDecl s && temApenas(s)) return true;
        }
        return false;
    }

    private static boolean pularTeste(TesteDecl t, ExecucaoTestes ctx) {
        return t.modo == 1 || (ctx.foco && t.modo != 2);
    }

    /** O grupo tem algum teste (que vai rodar, se `soRodar`)? */
    private static boolean grupoVisivel(GrupoDecl g, ExecucaoTestes ctx, boolean soRodar) {
        for (Object i : g.itens) {
            if (i instanceof TesteDecl t && (!soRodar || !pularTeste(t, ctx))) return true;
            if (i instanceof GrupoDecl s && grupoVisivel(s, ctx, soRodar)) return true;
        }
        return false;
    }

    private static void anotarTeste(String nome, int situacao, String mensagem) {
        String linha = switch (situacao) {
            case 0 -> "✓ " + nome;
            case 2 -> "○ " + nome + " (pulado)";
            default -> {
                StringBuilder s = new StringBuilder("✗ " + nome);
                if (mensagem != null) mensagem.lines().forEach(l -> s.append("\n    ").append(l));
                yield s.toString();
            }
        };
        escreverLinhaTeste(linha);
        RESULTADOS_TESTES.add(situacao);
    }

    private static void executarGrupo(GrupoDecl g, ExecucaoTestes ctx) {
        if (!grupoVisivel(g, ctx, false)) return;
        boolean vaiRodar = grupoVisivel(g, ctx, true);
        int caminhoAntes = ctx.caminho.size();
        ctx.caminho.add(g.nome);
        escreverLinhaTeste(g.nome);
        RECUO_TESTES++;
        String falhaAntes = null;
        if (vaiRodar) {
            for (Object h : g.antesTodos) {
                FalhaTeste f = rodarTeste(h);
                if (f != null) {
                    falhaAntes = "o gancho antesDeTodos falhou: " + textoDaFalha(f);
                    break;
                }
            }
        }
        @SuppressWarnings("unchecked")
        List<Object>[] par = new List[] {g.antesCada, g.depoisCada};
        ctx.cada.add(par);
        for (Object item : g.itens) {
            if (item instanceof TesteDecl t) {
                if (pularTeste(t, ctx)) {
                    anotarTeste(t.nome, 2, null);
                } else if (falhaAntes != null) {
                    anotarTeste(t.nome, 1, falhaAntes);
                } else {
                    rodarTesteDecl(t, ctx);
                }
            } else {
                executarGrupo((GrupoDecl) item, ctx);
            }
        }
        ctx.cada.remove(ctx.cada.size() - 1);
        if (vaiRodar) {
            for (Object h : g.depoisTodos) {
                FalhaTeste f = rodarTeste(h);
                if (f != null) {
                    anotarTeste("depoisDeTodos", 1, "o gancho depoisDeTodos falhou: " + textoDaFalha(f));
                    break;
                }
            }
        }
        RECUO_TESTES = Math.max(0, RECUO_TESTES - 1);
        while (ctx.caminho.size() > caminhoAntes) ctx.caminho.remove(ctx.caminho.size() - 1);
    }

    private static void rodarTesteDecl(TesteDecl t, ExecucaoTestes ctx) {
        if (t.falha != null) {
            anotarTeste(t.nome, 1, t.falha);
            return;
        }
        FalhaTeste erro = null;
        fora:
        for (List<Object>[] par : ctx.cada) {
            for (Object h : par[0]) {
                FalhaTeste f = rodarTeste(h);
                if (f != null) {
                    erro = new FalhaTeste("E3040", "o gancho antesDeCada falhou: " + textoDaFalha(f));
                    break fora;
                }
            }
        }
        if (erro == null) erro = rodarTeste(t.corpo, t.args);
        for (int i = ctx.cada.size() - 1; i >= 0; i--) {
            for (Object h : ctx.cada.get(i)[1]) {
                FalhaTeste f = rodarTeste(h);
                if (f != null && erro == null) {
                    erro = new FalhaTeste("E3040", "o gancho depoisDeCada falhou: " + textoDaFalha(f));
                }
            }
        }
        if (erro == null) anotarTeste(t.nome, 0, null);
        else anotarTeste(t.nome, 1, textoDaFalha(erro));
    }

    private static String nomeDoTeste(Object[] a) {
        Object v = argumento(a, 0);
        if (v instanceof String s) return s;
        if (v == null) throw new ErroDeTipo("faltou o nome do teste");
        throw new ErroDeTipo("o nome do teste precisa ser um texto, mas recebeu " + tipoDe(v));
    }

    private static Object funcaoDoTeste(Object v, String oQue) {
        if (v == null) throw new ErroDeTipo("faltou " + oQue);
        if (v instanceof String || v instanceof Number || v instanceof Boolean || v instanceof Character
            || v instanceof Collection<?> || v instanceof Map<?, ?> || v instanceof Tupla || v instanceof Class<?>) {
            throw new ErroDeTipo(oQue + " precisa ser uma função, mas recebeu " + tipoDe(v));
        }
        return v;
    }

    private static void declararTeste(TesteDecl t) {
        if (!PILHA_TESTES.isEmpty()) {
            PILHA_TESTES.get(PILHA_TESTES.size() - 1).itens.add(t);
            return;
        }
        ExecucaoTestes ctx = new ExecucaoTestes();
        @SuppressWarnings("unchecked")
        List<Object>[] par = new List[] {TOPO_TESTES.antesCada, TOPO_TESTES.depoisCada};
        ctx.cada.add(par);
        if (pularTeste(t, ctx)) anotarTeste(t.nome, 2, null);
        else rodarTesteDecl(t, ctx);
    }

    private static void testeSimples(Object[] a, int modo) {
        String nome = nomeDoTeste(a);
        Object corpo = funcaoDoTeste(argumento(a, 1), "o corpo do teste");
        declararTeste(new TesteDecl(nome, corpo, new Object[0], modo, null));
    }

    public static void testes_teste(Object... a) {
        testeSimples(a, 0);
    }

    public static void testes_pularTeste(Object... a) {
        testeSimples(a, 1);
    }

    public static void teste_pular(Object... a) {
        testeSimples(a, 1);
    }

    public static void testes_apenasTeste(Object... a) {
        testeSimples(a, 2);
    }

    public static void teste_apenas(Object... a) {
        testeSimples(a, 2);
    }

    public static void testes_testeParametrizado(Object... a) {
        teste_parametrizado(a);
    }

    public static void teste_parametrizado(Object... a) {
        String nome = nomeDoTeste(a);
        Object c = argumento(a, 1);
        List<Object> casos;
        if (c instanceof List<?> l) casos = new ArrayList<>(l);
        else if (c instanceof Tupla t) casos = new ArrayList<>(t.itens());
        else if (c == null) throw new ErroDeTipo("faltaram os casos do teste");
        else throw new ErroDeTipo("os casos de teste.parametrizado precisam estar num vetor, mas recebeu " + tipoDe(c));
        Object corpo = funcaoDoTeste(argumento(a, 2), "o corpo do teste");
        for (Object caso : casos) {
            String texto = mostrarTeste(caso);
            if (caso instanceof Tupla t) {
                declararTeste(new TesteDecl(nome + " " + texto, corpo, t.itens().toArray(), 0, null));
            } else {
                declararTeste(new TesteDecl(nome + " (" + texto + ")", corpo, new Object[] {caso}, 0, null));
            }
        }
    }

    public static void testes_grupo(Object... a) {
        String nome = nomeDoTeste(a);
        Object corpo = funcaoDoTeste(argumento(a, 1), "o corpo do grupo");
        GrupoDecl g = new GrupoDecl(nome);
        PILHA_TESTES.add(g);
        FalhaTeste f;
        try {
            f = rodarTeste(corpo);
        } finally {
            PILHA_TESTES.remove(PILHA_TESTES.size() - 1);
        }
        if (f != null) {
            // o erro ao montar o grupo vira um teste falho, e o resto continua
            g.itens.add(new TesteDecl("(ao montar o grupo)", null, new Object[0], 0, textoDaFalha(f)));
        }
        if (!PILHA_TESTES.isEmpty()) {
            PILHA_TESTES.get(PILHA_TESTES.size() - 1).itens.add(g);
            return;
        }
        ExecucaoTestes ctx = new ExecucaoTestes();
        @SuppressWarnings("unchecked")
        List<Object>[] par = new List[] {TOPO_TESTES.antesCada, TOPO_TESTES.depoisCada};
        ctx.cada.add(par);
        ctx.foco = temApenas(g);
        executarGrupo(g, ctx);
    }

    private static void ganchoTeste(Object[] a, int qual) {
        Object f = funcaoDoTeste(argumento(a, 0), "o gancho");
        GrupoDecl alvo;
        if (!PILHA_TESTES.isEmpty()) {
            alvo = PILHA_TESTES.get(PILHA_TESTES.size() - 1);
        } else if (qual == 0) {
            chamarValor(f);
            return;
        } else {
            alvo = TOPO_TESTES;
        }
        switch (qual) {
            case 0 -> alvo.antesTodos.add(f);
            case 1 -> alvo.depoisTodos.add(f);
            case 2 -> alvo.antesCada.add(f);
            default -> alvo.depoisCada.add(f);
        }
    }

    public static void testes_antesDeTodos(Object... a) {
        ganchoTeste(a, 0);
    }

    public static void testes_depoisDeTodos(Object... a) {
        ganchoTeste(a, 1);
    }

    public static void testes_antesDeCada(Object... a) {
        ganchoTeste(a, 2);
    }

    public static void testes_depoisDeCada(Object... a) {
        ganchoTeste(a, 3);
    }

    /** `3 testes, 2 passaram, 1 falhou, 1 pulado`. */
    private static String textoResumoTestes() {
        int total = RESULTADOS_TESTES.size();
        long passaram = RESULTADOS_TESTES.stream().filter(x -> x == 0).count();
        long falharam = RESULTADOS_TESTES.stream().filter(x -> x == 1).count();
        long pulados = RESULTADOS_TESTES.stream().filter(x -> x == 2).count();
        StringBuilder s = new StringBuilder(total + (total == 1 ? " teste" : " testes") + ", " + passaram
            + (passaram == 1 ? " passou" : " passaram"));
        if (falharam > 0) s.append(", ").append(falharam).append(falharam == 1 ? " falhou" : " falharam");
        if (pulados > 0) s.append(", ").append(pulados).append(pulados == 1 ? " pulado" : " pulados");
        return s.toString();
    }

    public static long testes_resumo(Object... a) {
        List<Object> depois = new ArrayList<>(TOPO_TESTES.depoisTodos);
        TOPO_TESTES.depoisTodos.clear();
        for (Object h : depois) chamarValor(h);
        System.out.println(textoResumoTestes());
        return RESULTADOS_TESTES.stream().filter(x -> x == 1).count();
    }

    // ----- afirmações -----------------------------------------------------------------

    private static String mostrarTeste(Object v) {
        return exibir(v, true, new IdentityHashMap<>());
    }

    private static String mensagemArg(Object[] a, int i) {
        return argumento(a, i) instanceof String s ? s : null;
    }

    /** O erro de uma afirmação que falhou (com a mensagem personalizada antes, se houver). */
    private static ErroDeAssercao falhaAfirmacao(String detalhe, String mensagem) {
        String texto;
        if (mensagem != null && detalhe.isEmpty()) texto = mensagem;
        else if (mensagem != null) texto = mensagem + "\n" + detalhe;
        else texto = detalhe;
        return new ErroDeAssercao(texto);
    }

    /** Um objeto de uma classe do programa, sem `==` próprio (compara campo a campo). */
    private static boolean objetoSemIgualdade(Object v) {
        if (v == null || v instanceof Throwable || v instanceof Enum<?> || v instanceof Record || v instanceof Nativo
            || v instanceof Tupla || v instanceof Intervalo || camposDoObjeto(v) == null) {
            return false;
        }
        try {
            return v.getClass().getMethod("equals", Object.class).getDeclaringClass() == Object.class
                && v.getClass().getInterfaces().length == 0;
        } catch (NoSuchMethodException e) {
            return false;
        }
    }

    private static boolean ehColecaoTeste(Object v) {
        return v instanceof List<?> || v instanceof Tupla || v instanceof Map<?, ?> || v instanceof Set<?>
            || v instanceof Erro || objetoSemIgualdade(v) || (v != null && temParaTexto(v)
                && !v.getClass().getName().startsWith("java.") && !(v instanceof Nativo));
    }

    /** A primeira diferença entre `obtido` e `esperado` (e o caminho até ela), ou nulo. */
    private static String diferencaTeste(Object obtido, Object esperado, List<String> caminho) {
        boolean listas = obtido instanceof List<?> && esperado instanceof List<?>;
        boolean tuplas = obtido instanceof Tupla && esperado instanceof Tupla;
        if (listas || tuplas) {
            List<?> a = listas ? (List<?>) obtido : ((Tupla) obtido).itens();
            List<?> b = listas ? (List<?>) esperado : ((Tupla) esperado).itens();
            for (int i = 0; i < Math.min(a.size(), b.size()); i++) {
                caminho.add("na posição " + i);
                String d = diferencaTeste(a.get(i), b.get(i), caminho);
                if (d != null) return d;
                caminho.remove(caminho.size() - 1);
            }
            if (a.size() != b.size()) {
                String el = b.size() == 1 ? "elemento" : "elementos";
                if (a.size() > b.size()) {
                    return "esperava " + b.size() + " " + el + ", veio " + a.size() + " (a mais na posição " + b.size()
                        + ": " + mostrarTeste(a.get(b.size())) + ")";
                }
                return "esperava " + b.size() + " " + el + ", veio " + a.size() + " (faltou a posição " + a.size() + ": "
                    + mostrarTeste(b.get(a.size())) + ")";
            }
            return null;
        }
        if (obtido instanceof Map<?, ?> x && esperado instanceof Map<?, ?> y) {
            for (Map.Entry<?, ?> e : y.entrySet()) {
                String nome = mostrarTeste(e.getKey());
                if (!x.containsKey(e.getKey())) return "faltou a chave " + nome;
                caminho.add("na chave " + nome);
                String d = diferencaTeste(x.get(e.getKey()), e.getValue(), caminho);
                if (d != null) return d;
                caminho.remove(caminho.size() - 1);
            }
            for (Object k : x.keySet()) {
                if (!y.containsKey(k)) return "a chave " + mostrarTeste(k) + " não era esperada";
            }
            return null;
        }
        if (obtido instanceof Set<?> x && esperado instanceof Set<?> y) {
            for (Object k : y) if (!x.contains(k)) return "faltou o elemento " + mostrarTeste(k);
            for (Object k : x) if (!y.contains(k)) return "o elemento " + mostrarTeste(k) + " não era esperado";
            return null;
        }
        if (obtido != esperado && objetoSemIgualdade(obtido) && objetoSemIgualdade(esperado)) {
            if (obtido.getClass() != esperado.getClass()) {
                return "esperava um objeto " + nomeDe(esperado.getClass()) + ", veio um objeto "
                    + nomeDe(obtido.getClass());
            }
            Map<String, Object> ca = camposDoObjeto(obtido);
            Map<String, Object> cb = camposDoObjeto(esperado);
            for (Map.Entry<String, Object> e : ca.entrySet()) {
                caminho.add("no campo `" + nomeDoMembro(e.getKey()) + "`");
                String d = diferencaTeste(e.getValue(), cb.get(e.getKey()), caminho);
                if (d != null) return d;
                caminho.remove(caminho.size() - 1);
            }
            return null;
        }
        if (obtido instanceof String a && esperado instanceof String b && !a.equals(b)
            && (a.contains("\n") || b.contains("\n"))) {
            String[] la = a.split("\n", -1);
            String[] lb = b.split("\n", -1);
            for (int i = 0; i < Math.max(la.length, lb.length); i++) {
                String u = i < la.length ? la[i] : null;
                String w = i < lb.length ? lb[i] : null;
                if (!Objects.equals(u, w)) {
                    caminho.add("na linha " + (i + 1) + " do texto");
                    return "esperava " + (w == null ? "o fim do texto" : aspas(w)) + ", veio "
                        + (u == null ? "o fim do texto" : aspas(u));
                }
            }
            return null;
        }
        if (igual(obtido, esperado)) return null;
        return "esperava " + mostrarTeste(esperado) + ", veio " + mostrarTeste(obtido);
    }

    public static void afirmar_igual(Object... a) {
        Object obtido = argumento(a, 0);
        Object esperado = argumento(a, 1);
        List<String> caminho = new ArrayList<>();
        String d = diferencaTeste(obtido, esperado, caminho);
        if (d == null) return;
        StringBuilder texto = new StringBuilder(caminho.isEmpty() ? d : String.join(", ", caminho) + ": " + d);
        if (!caminho.isEmpty() || (ehColecaoTeste(obtido) && ehColecaoTeste(esperado))) {
            String x = mostrarTeste(esperado);
            String y = mostrarTeste(obtido);
            Predicate<String> generico = t -> t.startsWith("<") && t.endsWith(">") && t.contains(" #");
            if (!generico.test(x) && !generico.test(y)) {
                texto.append("\n  esperado: ").append(x).append("\n  obtido:   ").append(y);
            }
        }
        throw falhaAfirmacao(texto.toString(), mensagemArg(a, 2));
    }

    public static void afirmar_diferente(Object... a) {
        Object obtido = argumento(a, 0);
        if (diferencaTeste(obtido, argumento(a, 1), new ArrayList<>()) == null) {
            throw falhaAfirmacao("esperava valores diferentes, mas os dois são " + mostrarTeste(obtido), mensagemArg(a, 2));
        }
    }

    private static void afirmarLogico(Object[] a, boolean quer) {
        Object v = argumento(a, 0);
        if (!(v instanceof Boolean b && b == quer)) {
            throw falhaAfirmacao("esperava " + (quer ? "verdadeiro" : "falso") + ", veio " + mostrarTeste(v),
                mensagemArg(a, 1));
        }
    }

    public static void afirmar_verdadeiro(Object... a) {
        afirmarLogico(a, true);
    }

    public static void afirmar_falso(Object... a) {
        afirmarLogico(a, false);
    }

    public static void afirmar_nulo(Object... a) {
        Object v = argumento(a, 0);
        if (v != null) throw falhaAfirmacao("esperava nulo, veio " + mostrarTeste(v), mensagemArg(a, 1));
    }

    public static void afirmar_naoNulo(Object... a) {
        if (argumento(a, 0) == null) throw falhaAfirmacao("esperava um valor, veio nulo", mensagemArg(a, 1));
    }

    private static double numeroAproximado(Object[] a, int i) {
        Object v = argumento(a, i);
        if (v instanceof Number n && !(v instanceof BigDecimal)) return n.doubleValue();
        throw new ErroDeTipo("afirmar.aproximado compara números, mas recebeu " + (i < a.length ? tipoDe(v) : "nada"));
    }

    public static void afirmar_aproximado(Object... a) {
        double x = numeroAproximado(a, 0);
        double y = numeroAproximado(a, 1);
        double tol = argumento(a, 2) instanceof Number n ? Math.abs(n.doubleValue()) : 1e-6;
        boolean ok = Math.abs(x - y) <= tol || (Double.isInfinite(x) && x == y);
        if (!ok) {
            double dif = Math.abs(x - y) * 1e12;
            dif = (dif < 9e18 ? Math.floor(dif + 0.5) : dif) / 1e12;
            throw falhaAfirmacao("esperava " + mostrarTeste(a[1]) + " (com tolerância " + texto(tol) + "), veio "
                + mostrarTeste(a[0]) + " (diferença de " + texto(dif) + ")", mensagemArg(a, 3));
        }
    }

    public static void afirmar_contem(Object... a) {
        Object col = argumento(a, 0);
        Object item = argumento(a, 1);
        boolean contem;
        if (col instanceof String t) {
            if (item instanceof String p) contem = t.contains(p);
            else if (item instanceof Character c) contem = t.indexOf(c) >= 0;
            else throw new ErroDeTipo("para procurar num texto, o item precisa ser texto ou caractere, mas recebeu "
                + tipoDe(item));
        } else if (col instanceof List<?> || col instanceof Tupla) {
            List<?> l = col instanceof List<?> x ? x : ((Tupla) col).itens();
            contem = false;
            for (Object x : l) {
                if (igual(x, item)) {
                    contem = true;
                    break;
                }
            }
        } else if (col instanceof Set<?> s) {
            contem = s.contains(item);
        } else if (col instanceof Map<?, ?> m) {
            contem = m.containsKey(item);
        } else {
            throw new ErroDeTipo("afirmar.contém procura em textos, vetores, tuplas, conjuntos e dicionários, mas recebeu "
                + tipoDe(col));
        }
        if (!contem) {
            throw falhaAfirmacao("esperava que " + mostrarTeste(col) + " contivesse "
                + (col instanceof Map<?, ?> ? "a chave " : "") + mostrarTeste(item), mensagemArg(a, 2));
        }
    }

    private static String chaveDeTipo(String t) {
        return texto_semAcentos(t).toLowerCase(Locale.ROOT);
    }

    public static void afirmar_tipo(Object... a) {
        Object v = argumento(a, 0);
        Object tipo = argumento(a, 1);
        boolean ok;
        String nome;
        if (tipo instanceof Class<?> k) {
            ok = k.isInstance(v) && !(v instanceof String) && !(v instanceof Number);
            nome = nomeDe(k);
        } else if (tipo instanceof String t) {
            List<String> nomes = new ArrayList<>();
            nomes.add(tipoDe(v));
            if (v instanceof Number && !(v instanceof BigDecimal) && !(v instanceof BigInteger)) nomes.add("número");
            if (v != null && !v.getClass().getName().startsWith("java.")) {
                for (Class<?> k = v.getClass(); k != null && k != Object.class && k != RuntimeException.class
                    && k != Exception.class && k != Throwable.class; k = k.getSuperclass()) {
                    nomes.add(nomeDe(k));
                }
            }
            String alvo = chaveDeTipo(t);
            ok = nomes.stream().anyMatch(n -> chaveDeTipo(n).equals(alvo));
            nome = t;
        } else if (tipo == null) {
            throw new ErroDeTipo("faltou o tipo esperado");
        } else {
            throw new ErroDeTipo("afirmar.tipo espera o nome do tipo (texto) ou uma classe, mas recebeu " + tipoDe(tipo));
        }
        if (!ok) {
            throw falhaAfirmacao("esperava um valor do tipo " + nome + ", veio " + tipoDe(v) + " (" + mostrarTeste(v) + ")",
                mensagemArg(a, 2));
        }
    }

    private static void afirmarOrdem(Object[] a, int quer) {
        Object x = argumento(a, 0);
        Object y = argumento(a, 1);
        int c;
        try {
            if (x == null || y == null) throw new ClassCastException();
            c = Integer.signum(comparar(x, y));
        } catch (ClassCastException | ErroDeTipo e) {
            throw falhaAfirmacao("não dá para comparar " + mostrarTeste(x) + " com " + mostrarTeste(y), mensagemArg(a, 2));
        }
        if (c != quer) {
            throw falhaAfirmacao("esperava um valor " + (quer > 0 ? "maior" : "menor") + " que " + mostrarTeste(y)
                + ", veio " + mostrarTeste(x), mensagemArg(a, 2));
        }
    }

    public static void afirmar_maiorQue(Object... a) {
        afirmarOrdem(a, 1);
    }

    public static void afirmar_menorQue(Object... a) {
        afirmarOrdem(a, -1);
    }

    // ----- reflexão --------------------------------------------------------------------

    /** Descrição de cada classe do programa, que a tradução registra. */
    private static final Map<Class<?>, Object[]> REFLEXOES = new HashMap<>();

    /**
     * Registra as classes do programa: para cada uma, a classe do Java, o nome,
     * o tipo, a mãe, os campos, os métodos, os decoradores e os decoradores de
     * cada membro (o primeiro texto de cada linha é o membro).
     */
    public static boolean registrarReflexoes(Object[] itens) {
        for (int i = 0; i + 7 < itens.length; i += 8) {
            REFLEXOES.put((Class<?>) itens[i], Arrays.copyOfRange(itens, i + 1, i + 8));
        }
        return true;
    }

    /** `refletir(valor)`: a descrição da classe do valor (ou da própria classe). */
    public static Reflexao refletir(Object v) {
        Class<?> c = v instanceof Class<?> k ? k : v == null ? null : v.getClass();
        Object[] d = c == null ? null : reflexaoDe(c);
        if (d != null) {
            Map<String, List<String>> de = new LinkedHashMap<>();
            for (String[] linha : (String[][]) d[6]) {
                de.put(linha[0], new ArrayList<>(Arrays.asList(linha).subList(1, linha.length)));
            }
            return new Reflexao((String) d[0], (String) d[1], (String) d[2],
                new ArrayList<>(Arrays.asList((String[]) d[3])),
                new ArrayList<>(Arrays.asList((String[]) d[4])),
                new ArrayList<>(Arrays.asList((String[]) d[5])), de);
        }
        Class<?> erro = v instanceof Class<?> k && Throwable.class.isAssignableFrom(k) ? k
            : v instanceof Throwable t ? erroDoGandr(t).getClass() : null;
        if (erro != null && Erro.class.isAssignableFrom(erro)) {
            return new Reflexao(nomeDe(erro), "classe", erro == Erro.class ? null : "Erro",
                new ArrayList<>(List.of("mensagem", "causa", "pilha")), new ArrayList<>(), new ArrayList<>(),
                new LinkedHashMap<>());
        }
        return new Reflexao(tipoDe(v), "primitivo", null, new ArrayList<>(), new ArrayList<>(), new ArrayList<>(),
            new LinkedHashMap<>());
    }

    /** A descrição registrada da classe ou da mais próxima entre as mães e as interfaces. */
    private static Object[] reflexaoDe(Class<?> c) {
        for (Class<?> k = c; k != null && k != Object.class; k = k.getSuperclass()) {
            Object[] d = REFLEXOES.get(k);
            if (d != null) return d;
            for (Class<?> i : k.getInterfaces()) {
                d = REFLEXOES.get(i);
                if (d != null) return d;
            }
        }
        return null;
    }

    /** Um valor como aparece dentro de uma coleção ou de um registro. */
    static String exibirDentro(Object v) {
        return exibir(v, true, new IdentityHashMap<>());
    }

    /**
     * `ajuda(erro)` dentro de um `pegue`: a mensagem do erro e a explicação do
     * código dele (ou da classe, para um erro criado pelo programa). `explicacoes`
     * alterna chave e texto; a tradução põe ali os códigos e as classes de erro.
     */
    public static void ajudaDoErro(Object v, String[] explicacoes) {
        if (!(v instanceof Throwable t)) {
            escreva(v);
            return;
        }
        Erro e = erroDoGandr(t);
        String classe = nomeDe(e.getClass());
        StringBuilder s = new StringBuilder(classe).append(": ").append(e.mensagem == null ? "" : e.mensagem);
        String codigo = codigoDoErro(t);
        String texto = codigo.equals("E3050") ? null : explicacaoDe(explicacoes, codigo);
        if (texto == null) texto = explicacaoDe(explicacoes, "#" + classe);
        if (texto != null) s.append("\n\n").append(texto);
        System.out.println(s);
    }

    private static String explicacaoDe(String[] pares, String chave) {
        for (int i = 0; i + 1 < pares.length; i += 2) {
            if (pares[i].equals(chave)) return pares[i + 1];
        }
        return null;
    }

    /** O erro do Gandr que corresponde a uma exceção do Java. */
    private static Erro erroDoGandr(Throwable t) {
        if (t instanceof Erro e) return e;
        String m = mensagemDoErroTeste(t);
        return switch (codigoDoErro(t)) {
            case "E3007" -> new ErroDeIndice(m);
            case "E3010" -> new ErroDeNulo(m);
            case "E3011" -> new ErroDeTipo(m);
            case "E3003" -> new ErroDeConversao(m);
            case "E3001", "E3002", "E3004", "E3006", "E3012" -> new ErroAritmetico(m);
            case "E3020" -> new Erro(m) {
                @Override
                public String toString() {
                    return "ErroDeEstouroDePilha: " + mensagem;
                }
            };
            default -> new Erro(m);
        };
    }

    public static Object afirmar_lanca(Object... a) {
        Object f = argumento(a, 0);
        Object classe = argumento(a, 1);
        if (f instanceof Class<?> || f instanceof String) {
            Object t = f;
            f = classe;
            classe = t;
        }
        f = funcaoDoTeste(f, "o primeiro argumento de afirmar.lança");
        String mensagem = mensagemArg(a, 2);
        Throwable erro = null;
        try {
            chamarValor(f);
        } catch (RuntimeException | StackOverflowError e) {
            erro = e;
        }
        if (erro == null) {
            String oQue = classe instanceof Class<?> k ? nomeDe(k) : classe instanceof String s ? s : "um erro";
            throw falhaAfirmacao("esperava que a função lançasse " + oQue + ", mas ela terminou sem erro", mensagem);
        }
        Erro valor = erroDoGandr(erro);
        boolean ok;
        if (classe == null) {
            ok = true;
        } else if (classe instanceof Class<?> k) {
            ok = k.isInstance(valor);
        } else if (classe instanceof String s) {
            String alvo = chaveDeTipo(s);
            ok = false;
            for (Class<?> k = valor.getClass(); k != null && k != RuntimeException.class; k = k.getSuperclass()) {
                if (chaveDeTipo(nomeDe(k)).equals(alvo)) {
                    ok = true;
                    break;
                }
            }
        } else {
            throw new ErroDeTipo("afirmar.lança espera uma classe de erro, mas recebeu " + tipoDe(classe));
        }
        if (!ok) {
            String esperado = classe instanceof Class<?> k ? nomeDe(k) : (String) classe;
            throw falhaAfirmacao("esperava que a função lançasse " + esperado + ", mas ela lançou "
                + nomeDe(valor.getClass()) + ": " + mensagemDoErroTeste(erro), mensagem);
        }
        return valor;
    }

    public static void afirmar_erro(Object... a) {
        String m = mensagemArg(a, 0);
        throw falhaAfirmacao("", m == null ? "o teste foi marcado como falho" : m);
    }

    public static void afirmar_saida(Object... a) {
        for (int i = 0; i < 3; i++) {
            Object v = argumento(a, i);
            String oQue = i == 0 ? "o caminho do programa" : i == 1 ? "a entrada" : "a saída esperada";
            if (v == null) throw new ErroDeTipo("faltou " + oQue);
            if (!(v instanceof String)) throw new ErroDeTipo(oQue + " precisa ser um texto, mas recebeu " + tipoDe(v));
        }
        throw new ErroDeAssercao("afirmar.saída precisa rodar outro programa, o que só funciona em `gandr testar`");
    }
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

/** Um valor da biblioteca com nome de tipo do Gandr (`resposta`, `conexão`). */
interface Nativo {
    String tipoGandr();
}

/** Uma função com valor padrão ou parâmetro variádico guardada num `Object`. */
@FunctionalInterface
interface FuncaoLivre {
    Object chamar(Object... args);
}

/** Funções de três e quatro parâmetros (o Java só tem até `BiFunction`). */
@FunctionalInterface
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
                throw new Erro("expressão regular inválida: opção desconhecida `" + c + "`: as opções são i, m e s"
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
final class Correspondencia {
    final String texto;
    final long inicio;
    final long fim;
    final List<String> grupos = new ArrayList<>();
    final Map<String, String> nomeados = new LinkedHashMap<>();

    Correspondencia(java.util.regex.Matcher m, Regex r, String alvo) {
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
            throw new ErroAritmetico("passo zero no intervalo");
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

    boolean contem(long x) {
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
    boolean temProximo();

    T proximo();

    @Override
    default boolean hasNext() {
        return temProximo();
    }

    @Override
    default T next() {
        if (!temProximo()) {
            throw new NoSuchElementException();
        }
        return proximo();
    }

    @Override
    default Iterator<T> iterator() {
        return this;
    }
}

/** O `Iterável<T>` do Gandr: `iterador()` devolve um iterador novo a cada laço. */
interface Iteravel<T> extends Iterable<T> {
    Iterador<T> iterador();

    @Override
    default Iterator<T> iterator() {
        return iterador();
    }
}

/**
 * O que uma função com `produzir` devolve. O corpo roda numa linha de execução
 * leve própria: cada `produzir` entrega um item e espera o próximo pedido, como a
 * máquina do Gandr pausa a função. Um erro no corpo volta para quem pediu o item.
 */
final class Gerador<T> implements Iterador<T>, Iteravel<T> {
    /** O corpo da função; `saida.produzir(x)` entrega `x`. */
    @FunctionalInterface
    interface Corpo<T> {
        void rodar(Saida<T> saida);
    }

    /** O lado de quem produz. */
    static final class Saida<T> {
        private final SynchronousQueue<Object> entregas = new SynchronousQueue<>();
        private final SynchronousQueue<Boolean> pedidos = new SynchronousQueue<>();

        public void produzir(T valor) {
            entregar(new Item(valor));
            esperar();
        }

        void entregar(Object o) {
            try {
                entregas.put(o);
            } catch (InterruptedException e) {
                throw new Parada();
            }
        }

        void esperar() {
            try {
                pedidos.take();
            } catch (InterruptedException e) {
                throw new Parada();
            }
        }
    }

    private record Item(Object valor) {
    }

    private record Falha(Throwable erro) {
    }

    private static final Object FIM = new Object();

    /** Encerra o corpo de um gerador que ninguém mais percorre. */
    private static final class Parada extends RuntimeException {
        Parada() {
            super(null, null, false, false);
        }
    }

    private static final java.lang.ref.Cleaner LIMPEZA = java.lang.ref.Cleaner.create();

    private final Corpo<T> corpo;
    private final Saida<T> saida = new Saida<>();
    private boolean iniciado;
    private boolean fim;
    private Item espiado;

    Gerador(Corpo<T> corpo) {
        this.corpo = corpo;
    }

    /**
     * A linha de execução do corpo: virtual a partir do Java 21, para caberem
     * muitos geradores abertos, e comum antes dele. `Thread.ofVirtual` é
     * procurado ao rodar porque o Java 17 não compila a chamada direta.
     */
    private static Thread linha(Runnable corpo) {
        try {
            Object fabrica = Thread.class.getMethod("ofVirtual").invoke(null);
            return (Thread) Class.forName("java.lang.Thread$Builder").getMethod("unstarted", Runnable.class).invoke(fabrica, corpo);
        } catch (ReflectiveOperationException semVirtual) {
            Thread comum = new Thread(corpo);
            comum.setDaemon(true);
            return comum;
        }
    }

    private void pedir() {
        if (fim || espiado != null) {
            return;
        }
        if (!iniciado) {
            iniciado = true;
            Saida<T> s = saida;
            Corpo<T> c = corpo;
            Thread fio = linha(() -> {
                try {
                    s.esperar();
                    c.rodar(s);
                    s.entregar(FIM);
                } catch (Parada p) {
                    // ninguém mais pede itens
                } catch (Throwable e) {
                    try {
                        s.entregas.put(new Falha(e));
                    } catch (InterruptedException i) {
                        // ninguém mais pede itens
                    }
                }
            });
            fio.start();
            LIMPEZA.register(this, fio::interrupt);
        }
        Object r;
        try {
            saida.pedidos.put(Boolean.TRUE);
            r = saida.entregas.take();
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            throw new Erro("o gerador foi interrompido");
        }
        if (r instanceof Item i) {
            espiado = i;
            return;
        }
        fim = true;
        if (r instanceof Falha f) {
            if (f.erro() instanceof RuntimeException x) {
                throw x;
            }
            if (f.erro() instanceof Error x) {
                throw x;
            }
            throw new RuntimeException(f.erro());
        }
    }

    @Override
    public boolean temProximo() {
        pedir();
        return espiado != null;
    }

    @Override
    @SuppressWarnings("unchecked")
    public T proximo() {
        pedir();
        if (espiado == null) {
            throw new Erro("o gerador já entregou todos os itens");
        }
        T v = (T) espiado.valor();
        espiado = null;
        return v;
    }

    @Override
    public Iterador<T> iterador() {
        return this;
    }

    @Override
    public Iterator<T> iterator() {
        return this;
    }

    @Override
    public String toString() {
        return "<Gerador>";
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
        String nome = Gandr.nomeDe(getClass());
        return mensagem == null || mensagem.isEmpty() ? nome : nome + ": " + mensagem;
    }
}

/** O registro `Reflexão` que `refletir` devolve. */
final class Reflexao {
    public final String nome;
    public final String tipo;
    public final String pai;
    public final List<String> campos;
    public final List<String> metodos;
    public final List<String> decoradores;
    public final Map<String, List<String>> decoradoresDe;

    Reflexao(String nome, String tipo, String pai, List<String> campos, List<String> metodos,
            List<String> decoradores, Map<String, List<String>> decoradoresDe) {
        this.nome = nome;
        this.tipo = tipo;
        this.pai = pai;
        this.campos = campos;
        this.metodos = metodos;
        this.decoradores = decoradores;
        this.decoradoresDe = decoradoresDe;
    }

    @Override
    public String toString() {
        return "Reflexão(nome: " + Gandr.exibirDentro(nome) + ", tipo: " + Gandr.exibirDentro(tipo)
            + ", pai: " + Gandr.exibirDentro(pai) + ", campos: " + Gandr.exibirDentro(campos)
            + ", métodos: " + Gandr.exibirDentro(metodos) + ", decoradores: " + Gandr.exibirDentro(decoradores)
            + ", decoradoresDe: " + Gandr.exibirDentro(decoradoresDe) + ")";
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

class ErroDeIndice extends Erro {
    public ErroDeIndice(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeIndice(String mensagem) {
        super(mensagem);
    }

    public ErroDeIndice() {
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

class ErroDeConversao extends Erro {
    public ErroDeConversao(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeConversao(String mensagem) {
        super(mensagem);
    }

    public ErroDeConversao() {
        super();
    }
}

class ErroAritmetico extends Erro {
    public ErroAritmetico(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroAritmetico(String mensagem) {
        super(mensagem);
    }

    public ErroAritmetico() {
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

class ErroDeAssercao extends Erro {
    public ErroDeAssercao(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroDeAssercao(String mensagem) {
        super(mensagem);
    }

    public ErroDeAssercao() {
        super();
    }
}

class ErroNaoImplementado extends Erro {
    public ErroNaoImplementado(String mensagem, Throwable causa) {
        super(mensagem, causa);
    }

    public ErroNaoImplementado(String mensagem) {
        super(mensagem);
    }

    public ErroNaoImplementado() {
        super();
    }
}

final class GandrPng {
    static final int MAIOR_IMAGEM = 1 << 26;
    static final byte[] ASSINATURA = {(byte) 137, 80, 78, 71, 13, 10, 26, 10};
    static final int[] TABELA_CRC = new int[256];

    static {
        for (int n = 0; n < 256; n++) {
            int c = n;
            for (int k = 0; k < 8; k++) {
                c = (c & 1) != 0 ? 0xEDB88320 ^ (c >>> 1) : c >>> 1;
            }
            TABELA_CRC[n] = c;
        }
    }

    static final class Falha extends Exception {
        Falha(String m) {
            super(m);
        }
    }

    final int largura;
    final int altura;
    final byte[] rgba;
    final int tipoCor;

    GandrPng(int largura, int altura, byte[] rgba, int tipoCor) {
        this.largura = largura;
        this.altura = altura;
        this.rgba = rgba;
        this.tipoCor = tipoCor;
    }

    static int crc32(byte[] d, int ini, int fim) {
        int c = 0xFFFFFFFF;
        for (int i = ini; i < fim; i++) {
            c = TABELA_CRC[(c ^ d[i]) & 0xFF] ^ (c >>> 8);
        }
        return c ^ 0xFFFFFFFF;
    }

    static int adler32(byte[] d, int n) {
        long a = 1, b = 0;
        for (int ini = 0; ini < n; ini += 5552) {
            int fim = Math.min(n, ini + 5552);
            for (int i = ini; i < fim; i++) {
                a += d[i] & 0xFF;
                b += a;
            }
            a %= 65521;
            b %= 65521;
        }
        return (int) ((b << 16) | a);
    }

    static final class Bytes {
        byte[] v = new byte[64];
        int n;

        void push(int b) {
            if (n == v.length) {
                v = Arrays.copyOf(v, v.length * 2);
            }
            v[n++] = (byte) b;
        }

        void push(byte[] d, int ini, int len) {
            while (n + len > v.length) {
                v = Arrays.copyOf(v, v.length * 2);
            }
            System.arraycopy(d, ini, v, n, len);
            n += len;
        }

        void be32(int x) {
            push(x >>> 24);
            push(x >>> 16);
            push(x >>> 8);
            push(x);
        }

        byte[] paraArray() {
            return Arrays.copyOf(v, n);
        }
    }

    static final class Bits {
        final byte[] d;
        final int fimDados;
        int pos;
        long buf;
        int n;

        Bits(byte[] d, int ini, int fim) {
            this.d = d;
            this.pos = ini;
            this.fimDados = fim;
        }

        int ler(int k) throws Falha {
            while (n < k) {
                if (pos >= fimDados) {
                    throw new Falha("os dados comprimidos acabaram antes do fim");
                }
                buf |= ((long) (d[pos++] & 0xFF)) << n;
                n += 8;
            }
            int r = (int) (buf & ((1L << k) - 1));
            buf >>>= k;
            n -= k;
            return r;
        }

        void alinhar() {
            int sobra = n % 8;
            buf >>>= sobra;
            n -= sobra;
        }
    }

    static final class Huffman {
        final int[] contagem = new int[16];
        final int[] simbolos;

        Huffman(int[] comp, int ini, int fim) throws Falha {
            for (int i = ini; i < fim; i++) {
                contagem[comp[i]]++;
            }
            int sobra = 1;
            for (int c = 1; c < 16; c++) {
                sobra = (sobra << 1) - contagem[c];
                if (sobra < 0) {
                    throw new Falha("tabela de Huffman com códigos demais");
                }
            }
            int[] desl = new int[16];
            for (int i = 1; i < 15; i++) {
                desl[i + 1] = desl[i] + contagem[i];
            }
            simbolos = new int[fim - ini];
            for (int s = 0; s < fim - ini; s++) {
                int c = comp[ini + s];
                if (c != 0) {
                    simbolos[desl[c]++] = s;
                }
            }
            contagem[0] = 0;
        }

        int decodificar(Bits b) throws Falha {
            int codigo = 0, primeiro = 0, indice = 0;
            for (int comp = 1; comp < 16; comp++) {
                codigo |= b.ler(1);
                int n = contagem[comp];
                if (codigo - n < primeiro) {
                    int i = indice + codigo - primeiro;
                    if (i < 0 || i >= simbolos.length) {
                        throw new Falha("código de Huffman inválido");
                    }
                    return simbolos[i];
                }
                indice += n;
                primeiro += n;
                primeiro <<= 1;
                codigo <<= 1;
            }
            throw new Falha("código de Huffman inválido");
        }
    }

    static final int[] BASE_COMP = {3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258};
    static final int[] EXTRA_COMP = {0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0};
    static final int[] BASE_DIST = {1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577};
    static final int[] EXTRA_DIST = {0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13};
    static final int[] ORDEM_COMPRIMENTOS = {16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15};

    static void blocoHuffman(Bits b, Bytes saida, Huffman lit, Huffman dist, long limite) throws Falha {
        while (true) {
            int s = lit.decodificar(b);
            if (s < 256) {
                saida.push(s);
            } else if (s == 256) {
                return;
            } else {
                int i = s - 257;
                if (i >= 29) {
                    throw new Falha("comprimento inválido");
                }
                int comp = BASE_COMP[i] + b.ler(EXTRA_COMP[i]);
                int d = dist.decodificar(b);
                if (d >= 30) {
                    throw new Falha("distância inválida");
                }
                int distancia = BASE_DIST[d] + b.ler(EXTRA_DIST[d]);
                if (distancia > saida.n) {
                    throw new Falha("distância antes do começo dos dados");
                }
                int ini = saida.n - distancia;
                for (int k = 0; k < comp; k++) {
                    saida.push(saida.v[ini + k]);
                }
            }
            if (saida.n > limite) {
                throw new Falha("os dados descomprimidos passam do tamanho esperado");
            }
        }
    }

    static byte[] inflar(byte[] d, int ini, int fimDados, long limite) throws Falha {
        Bits b = new Bits(d, ini, fimDados);
        Bytes saida = new Bytes();
        while (true) {
            boolean fim = b.ler(1) == 1;
            int tipo = b.ler(2);
            if (tipo == 0) {
                b.alinhar();
                int len = b.ler(16);
                int nlen = b.ler(16);
                if (len != (~nlen & 0xFFFF)) {
                    throw new Falha("bloco armazenado com tamanho corrompido");
                }
                if (b.pos + len > fimDados) {
                    throw new Falha("os dados comprimidos acabaram antes do fim");
                }
                saida.push(d, b.pos, len);
                b.pos += len;
            } else if (tipo == 1) {
                int[] l = new int[288];
                for (int i = 0; i < 288; i++) {
                    l[i] = i < 144 ? 8 : i < 256 ? 9 : i < 280 ? 7 : 8;
                }
                int[] dd = new int[30];
                Arrays.fill(dd, 5);
                blocoHuffman(b, saida, new Huffman(l, 0, 288), new Huffman(dd, 0, 30), limite);
            } else if (tipo == 2) {
                int nlit = b.ler(5) + 257;
                int ndist = b.ler(5) + 1;
                int ncod = b.ler(4) + 4;
                if (nlit > 286 || ndist > 30) {
                    throw new Falha("bloco dinâmico com códigos demais");
                }
                int[] compCod = new int[19];
                for (int k = 0; k < ncod; k++) {
                    compCod[ORDEM_COMPRIMENTOS[k]] = b.ler(3);
                }
                Huffman cod = new Huffman(compCod, 0, 19);
                int total = nlit + ndist;
                int[] comps = new int[total + 140];
                int n = 0;
                while (n < total) {
                    int s = cod.decodificar(b);
                    if (s <= 15) {
                        comps[n++] = s;
                    } else if (s == 16) {
                        if (n == 0) {
                            throw new Falha("repetição sem comprimento anterior");
                        }
                        int ultimo = comps[n - 1];
                        int r = 3 + b.ler(2);
                        for (int k = 0; k < r; k++) {
                            comps[n++] = ultimo;
                        }
                    } else if (s == 17) {
                        n += 3 + b.ler(3);
                    } else {
                        n += 11 + b.ler(7);
                    }
                }
                if (n > total) {
                    throw new Falha("comprimentos demais no bloco dinâmico");
                }
                if (comps[256] == 0) {
                    throw new Falha("bloco dinâmico sem o código de fim");
                }
                blocoHuffman(b, saida, new Huffman(comps, 0, nlit), new Huffman(comps, nlit, total), limite);
            } else {
                throw new Falha("tipo de bloco deflate inválido");
            }
            if (saida.n > limite) {
                throw new Falha("os dados descomprimidos passam do tamanho esperado");
            }
            if (fim) {
                return saida.paraArray();
            }
        }
    }

    static byte[] inflarZlib(byte[] d, long limite) throws Falha {
        if (d.length < 6) {
            throw new Falha("dados zlib curtos demais");
        }
        int cmf = d[0] & 0xFF, flg = d[1] & 0xFF;
        if ((cmf & 0x0F) != 8 || (cmf >> 4) > 7) {
            throw new Falha("os dados não usam deflate");
        }
        if (((cmf << 8) | flg) % 31 != 0) {
            throw new Falha("cabeçalho zlib corrompido");
        }
        if ((flg & 0x20) != 0) {
            throw new Falha("dicionário zlib predefinido não é aceito");
        }
        byte[] saida = inflar(d, 2, d.length, limite);
        int n = d.length;
        int esperado = ((d[n - 4] & 0xFF) << 24) | ((d[n - 3] & 0xFF) << 16) | ((d[n - 2] & 0xFF) << 8) | (d[n - 1] & 0xFF);
        if (adler32(saida, saida.length) != esperado) {
            throw new Falha("a soma Adler-32 não confere: os dados estão corrompidos");
        }
        return saida;
    }

    static final class Escritor {
        final Bytes saida = new Bytes();
        long buf;
        int n;

        void bits(int v, int k) {
            buf |= ((long) v & 0xFFFFFFFFL) << n;
            n += k;
            while (n >= 8) {
                saida.push((int) buf);
                buf >>>= 8;
                n -= 8;
            }
        }

        void codigo(int c, int k) {
            int r = 0;
            for (int i = 0; i < k; i++) {
                r |= ((c >> i) & 1) << (k - 1 - i);
            }
            bits(r, k);
        }

        byte[] terminar() {
            if (n > 0) {
                saida.push((int) buf);
            }
            return saida.paraArray();
        }
    }

    static void literalFixo(Escritor e, int s) {
        if (s <= 143) {
            e.codigo(0x30 + s, 8);
        } else if (s <= 255) {
            e.codigo(0x190 + s - 144, 9);
        } else if (s <= 279) {
            e.codigo(s - 256, 7);
        } else {
            e.codigo(0xC0 + s - 280, 8);
        }
    }

    static int indiceBase(int[] base, int v) {
        for (int i = base.length - 1; i >= 0; i--) {
            if (base[i] <= v) {
                return i;
            }
        }
        return 0;
    }

    static byte[] deflateFixo(byte[] d, int len) {
        final int JANELA = 32 * 1024, BITS = 15, CADEIA = 64;
        int[] cabeca = new int[1 << BITS];
        Arrays.fill(cabeca, -1);
        int[] anterior = new int[Math.max(len, 1)];
        Escritor e = new Escritor();
        e.bits(1, 1);
        e.bits(1, 2);
        int i = 0;
        while (i < len) {
            int melhorN = 0, melhorD = 0;
            if (i + 2 < len) {
                int cand = cabeca[disp(d, i, BITS)];
                int voltas = 0;
                while (cand != -1 && i - cand <= JANELA && voltas < CADEIA) {
                    int max = Math.min(len - i, 258);
                    int n = 0;
                    while (n < max && d[cand + n] == d[i + n]) {
                        n++;
                    }
                    if (n > melhorN) {
                        melhorN = n;
                        melhorD = i - cand;
                        if (n == max) {
                            break;
                        }
                    }
                    cand = anterior[cand];
                    voltas++;
                }
            }
            if (melhorN >= 3) {
                for (int k = 0; k < melhorN; k++) {
                    int j = i + k;
                    if (j + 2 < len) {
                        int h = disp(d, j, BITS);
                        anterior[j] = cabeca[h];
                        cabeca[h] = j;
                    }
                }
                int c = indiceBase(BASE_COMP, melhorN);
                literalFixo(e, 257 + c);
                e.bits(melhorN - BASE_COMP[c], EXTRA_COMP[c]);
                int jd = indiceBase(BASE_DIST, melhorD);
                e.codigo(jd, 5);
                e.bits(melhorD - BASE_DIST[jd], EXTRA_DIST[jd]);
                i += melhorN;
            } else {
                if (i + 2 < len) {
                    int h = disp(d, i, BITS);
                    anterior[i] = cabeca[h];
                    cabeca[h] = i;
                }
                literalFixo(e, d[i] & 0xFF);
                i++;
            }
        }
        literalFixo(e, 256);
        return e.terminar();
    }

    static int disp(byte[] d, int i, int bits) {
        int v = ((d[i] & 0xFF) << 16) | ((d[i + 1] & 0xFF) << 8) | (d[i + 2] & 0xFF);
        return (int) ((((long) v * 2654435761L) & 0xFFFFFFFFL) >>> (32 - bits));
    }

    static byte[] deflateArmazenado(byte[] d, int len) {
        Bytes s = new Bytes();
        if (len == 0) {
            s.push(1);
            s.push(0);
            s.push(0);
            s.push(0xFF);
            s.push(0xFF);
            return s.paraArray();
        }
        for (int ini = 0; ini < len; ini += 65535) {
            int t = Math.min(65535, len - ini);
            s.push(ini + t >= len ? 1 : 0);
            s.push(t);
            s.push(t >>> 8);
            s.push(~t);
            s.push(~t >>> 8);
            s.push(d, ini, t);
        }
        return s.paraArray();
    }

    static byte[] deflateZlib(byte[] d, int len) {
        byte[] fixo = deflateFixo(d, len);
        byte[] corpo = fixo.length <= len + 5 ? fixo : deflateArmazenado(d, len);
        Bytes s = new Bytes();
        s.push(0x78);
        s.push(0x01);
        s.push(corpo, 0, corpo.length);
        s.be32(adler32(d, len));
        return s.paraArray();
    }

    static int paeth(int a, int b, int c) {
        int p = a + b - c;
        int pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
        if (pa <= pb && pa <= pc) {
            return a;
        }
        return pb <= pc ? b : c;
    }

    static byte[] desfiltrar(byte[] dados, int base, int linhas, int bl, int bpp) throws Falha {
        byte[] r = new byte[linhas * bl];
        for (int y = 0; y < linhas; y++) {
            int ini = base + y * (bl + 1);
            if (ini >= dados.length) {
                throw new Falha("faltam linhas na imagem");
            }
            int filtro = dados[ini] & 0xFF;
            if (ini + 1 + bl > dados.length) {
                throw new Falha("faltam bytes numa linha da imagem");
            }
            for (int x = 0; x < bl; x++) {
                int a = x >= bpp ? r[y * bl + x - bpp] & 0xFF : 0;
                int b = y > 0 ? r[(y - 1) * bl + x] & 0xFF : 0;
                int c = x >= bpp && y > 0 ? r[(y - 1) * bl + x - bpp] & 0xFF : 0;
                int v = dados[ini + 1 + x] & 0xFF;
                int s;
                switch (filtro) {
                    case 0 -> s = v;
                    case 1 -> s = v + a;
                    case 2 -> s = v + b;
                    case 3 -> s = v + (a + b) / 2;
                    case 4 -> s = v + paeth(a, b, c);
                    default -> throw new Falha("filtro de linha desconhecido (" + filtro + ")");
                }
                r[y * bl + x] = (byte) s;
            }
        }
        return r;
    }

    static int canais(int tipo) {
        return switch (tipo) {
            case 0, 3 -> 1;
            case 4 -> 2;
            case 2 -> 3;
            default -> 4;
        };
    }

    static int amostra(byte[] linha, int i, int bits) {
        if (bits == 16) {
            return ((linha[2 * i] & 0xFF) << 8) | (linha[2 * i + 1] & 0xFF);
        }
        if (bits == 8) {
            return linha[i] & 0xFF;
        }
        int porByte = 8 / bits;
        int b = linha[i / porByte] & 0xFF;
        int desl = 8 - bits * (i % porByte + 1);
        return (b >> desl) & ((1 << bits) - 1);
    }

    static int oito(int v, int bits) {
        if (bits == 16) {
            return v >> 8;
        }
        if (bits == 8) {
            return v;
        }
        return v * 255 / ((1 << bits) - 1);
    }

    static int be32(byte[] b, int p) {
        return ((b[p] & 0xFF) << 24) | ((b[p + 1] & 0xFF) << 16) | ((b[p + 2] & 0xFF) << 8) | (b[p + 3] & 0xFF);
    }

    static final int[][] ADAM7 = {{0, 0, 8, 8}, {4, 0, 8, 8}, {0, 4, 4, 8}, {2, 0, 4, 4}, {0, 2, 2, 4}, {1, 0, 2, 2}, {0, 1, 1, 2}};

    static GandrPng decodificar(byte[] b) throws Falha {
        if (b.length < 8 || !Arrays.equals(Arrays.copyOf(b, 8), ASSINATURA)) {
            throw new Falha("o arquivo não começa com a assinatura do PNG");
        }
        int pos = 8;
        boolean temCab = false, entrelacado = false, terminou = false;
        int largura = 0, altura = 0, bits = 0, tipoCor = 0;
        byte[] paleta = new byte[0];
        byte[] alfaPaleta = new byte[0];
        int[] transparente = null;
        Bytes idat = new Bytes();
        while ((long) pos + 12 <= b.length) {
            long len = be32(b, pos) & 0xFFFFFFFFL;
            String nome = new String(b, pos + 4, 4, java.nio.charset.StandardCharsets.UTF_8);
            long fimL = pos + 12 + len;
            if (fimL > b.length) {
                throw new Falha("o pedaço " + nome + " passa do fim do arquivo");
            }
            int fim = (int) fimL;
            int ini = pos + 8;
            int l = (int) len;
            if (crc32(b, pos + 4, pos + 8 + l) != be32(b, fim - 4)) {
                throw new Falha("o CRC do pedaço " + nome + " não confere: o arquivo está corrompido");
            }
            switch (nome) {
                case "IHDR" -> {
                    if (l != 13) {
                        throw new Falha("pedaço IHDR com tamanho errado");
                    }
                    long lg = be32(b, ini) & 0xFFFFFFFFL;
                    long al = be32(b, ini + 4) & 0xFFFFFFFFL;
                    int bt = b[ini + 8] & 0xFF, tc = b[ini + 9] & 0xFF;
                    boolean valido = (tc == 0 && (bt == 1 || bt == 2 || bt == 4 || bt == 8 || bt == 16))
                            || (tc == 3 && (bt == 1 || bt == 2 || bt == 4 || bt == 8))
                            || ((tc == 2 || tc == 4 || tc == 6) && (bt == 8 || bt == 16));
                    if (!valido) {
                        throw new Falha("combinação de tipo de cor " + tc + " e " + bt + " bits não existe no PNG");
                    }
                    if (b[ini + 10] != 0 || b[ini + 11] != 0 || (b[ini + 12] & 0xFF) > 1) {
                        throw new Falha("método de compressão, filtro ou entrelaçamento desconhecido");
                    }
                    if (lg == 0 || al == 0 || lg * al > MAIOR_IMAGEM) {
                        throw new Falha("tamanho de imagem não aceito (" + lg + " x " + al + ")");
                    }
                    temCab = true;
                    largura = (int) lg;
                    altura = (int) al;
                    bits = bt;
                    tipoCor = tc;
                    entrelacado = b[ini + 12] == 1;
                }
                case "PLTE" -> paleta = Arrays.copyOfRange(b, ini, ini + l / 3 * 3);
                case "tRNS" -> {
                    if (!temCab) {
                        throw new Falha("pedaço tRNS antes do IHDR");
                    }
                    if (tipoCor == 3) {
                        alfaPaleta = Arrays.copyOfRange(b, ini, ini + l);
                    } else if (tipoCor == 0 && l >= 2) {
                        transparente = new int[] {((b[ini] & 0xFF) << 8) | (b[ini + 1] & 0xFF), 0, 0};
                    } else if (tipoCor == 2 && l >= 6) {
                        transparente = new int[] {((b[ini] & 0xFF) << 8) | (b[ini + 1] & 0xFF), ((b[ini + 2] & 0xFF) << 8) | (b[ini + 3] & 0xFF), ((b[ini + 4] & 0xFF) << 8) | (b[ini + 5] & 0xFF)};
                    }
                }
                case "IDAT" -> idat.push(b, ini, l);
                case "IEND" -> terminou = true;
                default -> {
                    if (b[pos + 4] >= 'A' && b[pos + 4] <= 'Z') {
                        throw new Falha("pedaço obrigatório desconhecido: " + nome);
                    }
                }
            }
            if (terminou) {
                break;
            }
            pos = fim;
        }
        if (!temCab) {
            throw new Falha("o arquivo não tem o pedaço IHDR");
        }
        if (!terminou) {
            throw new Falha("o arquivo acaba sem o pedaço IEND");
        }
        if (tipoCor == 3 && paleta.length == 0) {
            throw new Falha("imagem com paleta sem o pedaço PLTE");
        }
        int[][] passos = entrelacado ? ADAM7 : new int[][] {{0, 0, 1, 1}};
        int nc = canais(tipoCor);
        int bpp = Math.max(1, (nc * bits + 7) / 8);
        long esperado = 0;
        for (int[] p : passos) {
            long l = (largura + p[2] - 1 - p[0]) / p[2];
            long a = (altura + p[3] - 1 - p[1]) / p[3];
            if (l > 0 && a > 0) {
                esperado += a * ((l * nc * bits + 7) / 8 + 1);
            }
        }
        byte[] bruto = inflarZlib(idat.paraArray(), esperado);
        if (bruto.length < esperado) {
            throw new Falha("faltam dados de pixels na imagem");
        }
        byte[] rgba = new byte[largura * altura * 4];
        int ini = 0;
        for (int[] p : passos) {
            int l = (largura + p[2] - 1 - p[0]) / p[2];
            int a = (altura + p[3] - 1 - p[1]) / p[3];
            if (l == 0 || a == 0) {
                continue;
            }
            int bl = (l * nc * bits + 7) / 8;
            byte[] linhas = desfiltrar(bruto, ini, a, bl, bpp);
            ini += a * (bl + 1);
            byte[] linha = new byte[bl];
            for (int y = 0; y < a; y++) {
                System.arraycopy(linhas, y * bl, linha, 0, bl);
                for (int x = 0; x < l; x++) {
                    int px = p[0] + x * p[2], py = p[1] + y * p[3];
                    int k = (py * largura + px) * 4;
                    int r, g, bb, al;
                    switch (tipoCor) {
                        case 0 -> {
                            int v = amostra(linha, x, bits);
                            r = g = bb = oito(v, bits);
                            al = transparente != null && transparente[0] == v ? 0 : 255;
                        }
                        case 2 -> {
                            int s0 = amostra(linha, x * 3, bits), s1 = amostra(linha, x * 3 + 1, bits), s2 = amostra(linha, x * 3 + 2, bits);
                            al = transparente != null && transparente[0] == s0 && transparente[1] == s1 && transparente[2] == s2 ? 0 : 255;
                            r = oito(s0, bits);
                            g = oito(s1, bits);
                            bb = oito(s2, bits);
                        }
                        case 3 -> {
                            int i = amostra(linha, x, bits);
                            if (i * 3 + 2 >= paleta.length) {
                                throw new Falha("índice " + i + " fora da paleta");
                            }
                            r = paleta[i * 3] & 0xFF;
                            g = paleta[i * 3 + 1] & 0xFF;
                            bb = paleta[i * 3 + 2] & 0xFF;
                            al = i < alfaPaleta.length ? alfaPaleta[i] & 0xFF : 255;
                        }
                        case 4 -> {
                            r = g = bb = oito(amostra(linha, x * 2, bits), bits);
                            al = oito(amostra(linha, x * 2 + 1, bits), bits);
                        }
                        default -> {
                            r = oito(amostra(linha, x * 4, bits), bits);
                            g = oito(amostra(linha, x * 4 + 1, bits), bits);
                            bb = oito(amostra(linha, x * 4 + 2, bits), bits);
                            al = oito(amostra(linha, x * 4 + 3, bits), bits);
                        }
                    }
                    rgba[k] = (byte) r;
                    rgba[k + 1] = (byte) g;
                    rgba[k + 2] = (byte) bb;
                    rgba[k + 3] = (byte) al;
                }
            }
        }
        return new GandrPng(largura, altura, rgba, tipoCor);
    }

    static void pedaco(Bytes s, String tipo, byte[] dados) {
        s.be32(dados.length);
        int ini = s.n;
        for (int i = 0; i < 4; i++) {
            s.push(tipo.charAt(i));
        }
        s.push(dados, 0, dados.length);
        s.be32(crc32(s.v, ini, s.n));
    }

    static byte[] filtrar(byte[] linhas, int altura, int bl, int bpp) {
        Bytes r = new Bytes();
        byte[] cand = new byte[bl];
        byte[] melhor = new byte[bl];
        for (int y = 0; y < altura; y++) {
            int base = y * bl;
            int melhorFiltro = 0;
            long melhorSoma = Long.MAX_VALUE;
            for (int f = 0; f < 5; f++) {
                long soma = 0;
                for (int x = 0; x < bl; x++) {
                    int v = linhas[base + x] & 0xFF;
                    int a = x >= bpp ? linhas[base + x - bpp] & 0xFF : 0;
                    int b = y > 0 ? linhas[base - bl + x] & 0xFF : 0;
                    int c = x >= bpp && y > 0 ? linhas[base - bl + x - bpp] & 0xFF : 0;
                    int s = switch (f) {
                        case 0 -> v;
                        case 1 -> v - a;
                        case 2 -> v - b;
                        case 3 -> v - (a + b) / 2;
                        default -> v - paeth(a, b, c);
                    };
                    cand[x] = (byte) s;
                    soma += Math.abs((int) cand[x]);
                }
                if (soma < melhorSoma) {
                    melhorSoma = soma;
                    melhorFiltro = f;
                    System.arraycopy(cand, 0, melhor, 0, bl);
                }
            }
            r.push(melhorFiltro);
            r.push(melhor, 0, bl);
        }
        return r.paraArray();
    }

    static byte[] codificar(int largura, int altura, byte[] rgba) {
        boolean opaca = true;
        for (int i = 3; i < rgba.length; i += 4) {
            if ((rgba[i] & 0xFF) != 255) {
                opaca = false;
                break;
            }
        }
        int canais = opaca ? 3 : 4;
        byte[] linhas;
        if (opaca) {
            linhas = new byte[largura * altura * 3];
            for (int i = 0, j = 0; i < rgba.length; i += 4) {
                linhas[j++] = rgba[i];
                linhas[j++] = rgba[i + 1];
                linhas[j++] = rgba[i + 2];
            }
        } else {
            linhas = rgba.clone();
        }
        byte[] filtrado = filtrar(linhas, altura, largura * canais, canais);
        Bytes s = new Bytes();
        s.push(ASSINATURA, 0, 8);
        Bytes ihdr = new Bytes();
        ihdr.be32(largura);
        ihdr.be32(altura);
        ihdr.push(8);
        ihdr.push(opaca ? 2 : 6);
        ihdr.push(0);
        ihdr.push(0);
        ihdr.push(0);
        pedaco(s, "IHDR", ihdr.paraArray());
        pedaco(s, "IDAT", deflateZlib(filtrado, filtrado.length));
        pedaco(s, "IEND", new byte[0]);
        return s.paraArray();
    }

    static String base64(byte[] d) {
        return Base64.getEncoder().encodeToString(d);
    }
}
