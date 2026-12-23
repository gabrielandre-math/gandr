public class Media {
    public static void main(String[] args) {
        double[] notas = {7.0, 8.5, 5.5};
        double soma = 0.0;
        for (double nota : notas) {
            soma += nota;
        }
        System.out.println("Média: " + soma / 3);
    }
}
