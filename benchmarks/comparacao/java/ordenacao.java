// Mesmo programa de benchmarks/ordenacao.gandr.
import java.util.Arrays;

public class ordenacao {
    static long[] gerar(int n) {
        long[] v = new long[n];
        long x = 12345;
        for (int i = 0; i < n; i++) {
            x = (x * 1103515245L + 12345) % 2147483648L;
            v[i] = x % 1000000;
        }
        return v;
    }

    static void rapida(long[] v, int ini, int fim) {
        int i = ini;
        int j = fim;
        long pivo = v[(ini + fim) / 2];
        while (i <= j) {
            while (v[i] < pivo) {
                i += 1;
            }
            while (v[j] > pivo) {
                j -= 1;
            }
            if (i <= j) {
                long t = v[i];
                v[i] = v[j];
                v[j] = t;
                i += 1;
                j -= 1;
            }
        }
        if (ini < j) {
            rapida(v, ini, j);
        }
        if (i < fim) {
            rapida(v, i, fim);
        }
    }

    static void intercalar(long[] v, long[] aux, int ini, int meio, int fim) {
        int i = ini;
        int j = meio;
        int k = ini;
        while (i < meio && j < fim) {
            if (v[i] <= v[j]) {
                aux[k] = v[i];
                i += 1;
            } else {
                aux[k] = v[j];
                j += 1;
            }
            k += 1;
        }
        while (i < meio) {
            aux[k] = v[i];
            i += 1;
            k += 1;
        }
        while (j < fim) {
            aux[k] = v[j];
            j += 1;
            k += 1;
        }
        for (int p = ini; p < fim; p++) {
            v[p] = aux[p];
        }
    }

    static void porIntercalacao(long[] v, long[] aux, int ini, int fim) {
        if (fim - ini < 2) {
            return;
        }
        int meio = (ini + fim) / 2;
        porIntercalacao(v, aux, ini, meio);
        porIntercalacao(v, aux, meio, fim);
        intercalar(v, aux, ini, meio, fim);
    }

    static boolean estaOrdenado(long[] v) {
        for (int i = 1; i < v.length; i++) {
            if (v[i - 1] > v[i]) {
                return false;
            }
        }
        return true;
    }

    static String logico(boolean b) {
        return b ? "verdadeiro" : "falso";
    }

    public static void main(String[] args) {
        int n = 100000;
        long[] a = gerar(n);
        rapida(a, 0, n - 1);
        long[] b = gerar(n);
        long[] aux = gerar(n);
        porIntercalacao(b, aux, 0, n);
        long[] c = gerar(n);
        Arrays.sort(c);
        System.out.println(logico(estaOrdenado(a)) + " " + logico(estaOrdenado(b)) + " "
                + logico(estaOrdenado(c)) + " " + a[0] + " " + a[n - 1] + " " + b[n / 2] + " " + c[n / 3]);
    }
}
