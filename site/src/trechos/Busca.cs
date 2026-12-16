public class Busca {
    static int BuscaBinaria(int[] v, int alvo) {
        int inicio = 0;
        int fim = v.Length - 1;
        while (inicio <= fim) {
            int meio = (inicio + fim) / 2;
            if (v[meio] == alvo) { return meio; }
            else if (v[meio] < alvo) { inicio = meio + 1; }
            else { fim = meio - 1; }
        }
        return -1;
    }

    public static void Main() {
        System.Console.WriteLine(BuscaBinaria(new[] {2, 5, 8, 12, 16, 23, 38}, 23));
    }
}
