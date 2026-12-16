# Mesmo programa de benchmarks/fibonacci.gandr.
def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)


print(fib(30))
