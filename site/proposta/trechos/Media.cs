class Media {
    static void Main() {
        double[] notas = {7.0, 8.5, 5.5};
        double soma = 0.0;
        foreach (double nota in notas) {
            soma += nota;
        }
        System.Console.WriteLine("Média: " + soma / 3);
    }
}
