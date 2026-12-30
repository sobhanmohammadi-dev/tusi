#!/usr/bin/env python3
"""External symbolic benchmark script for v0.4.0.

Runs equivalent documented cases in SymPy and SymEngine. It is a
cross-language comparison: Python interpreter overhead is included in all
Python timings, and the data structures and algorithms differ. It is not a
direct microbenchmark of equal implementations.

Run with a Python environment that has sympy and symengine installed.
"""

import time
import sys


def report(name, iterations, elapsed_ns, checksum):
    per_op = elapsed_ns / iterations
    print(
        f"{name:<38} {iterations:>10} iterations  {elapsed_ns:>14} ns total  "
        f"{per_op:>10.1f} ns/op  checksum={checksum}"
    )


def bench(name, function, iterations):
    checksum = 0
    start = time.perf_counter_ns()
    for _ in range(iterations):
        result = function()
        checksum ^= len(str(result))
    elapsed = time.perf_counter_ns() - start
    report(name, iterations, elapsed, checksum)


def run_sympy():
    import sympy

    x, y = sympy.symbols("x y")
    print(f"sympy {sympy.__version__} (python {sys.version.split()[0]})")

    parse_source = "x**3 + 2*x**2 + 3*x + 4"
    diff_expr = sympy.sympify("x**5 + 3*x**2 + sin(2*x) + exp(x**2)")
    simplify_expr = sympy.sympify("sin(-x) + Abs(-3) + exp(0) + x**3")
    integrate_expr = sympy.sympify("3*x**2 + sin(2*x) + exp(x)")
    expand_expr = sympy.sympify("(1 + x + y)**4 * (1 - x + y)**4")
    gcd_left = sympy.sympify("x**4 - 1")
    gcd_right = sympy.sympify("x**3 - 1")
    solve_expr = sympy.sympify("x**2 - 3*x + 2")

    bench("sympy::parse", lambda: sympy.sympify(parse_source), 2_000)
    bench("sympy::differentiate", lambda: sympy.diff(diff_expr, x), 500)
    bench("sympy::simplify", lambda: sympy.simplify(simplify_expr), 200)
    bench("sympy::integrate", lambda: sympy.integrate(integrate_expr, x), 200)
    bench("sympy::expand", lambda: sympy.expand(expand_expr), 300)
    bench("sympy::poly_gcd", lambda: sympy.gcd(gcd_left, gcd_right), 300)
    bench("sympy::solve_quadratic", lambda: sympy.solve(solve_expr, x), 300)


def run_symengine():
    import symengine

    x, y = symengine.symbols("x y")
    print(f"symengine {symengine.__version__} (python {sys.version.split()[0]})")

    parse_source = "x**3 + 2*x**2 + 3*x + 4"
    diff_expr = symengine.sympify("x**5 + 3*x**2 + sin(2*x) + exp(x**2)")
    expand_expr = symengine.sympify("(1 + x + y)**4 * (1 - x + y)**4")

    bench("symengine::parse", lambda: symengine.sympify(parse_source), 2_000)
    bench("symengine::differentiate", lambda: symengine.diff(diff_expr, x), 500)
    bench("symengine::expand", lambda: symengine.expand(expand_expr), 300)
    print("symengine::simplify, integrate, poly_gcd, solve_quadratic: not exposed by symengine 0.16")


def main():
    print(f"external symbolic benchmark, python {sys.version.split()[0]}")
    print()
    for runner in (run_sympy, run_symengine):
        try:
            runner()
        except ImportError as error:
            print(f"{runner.__name__}: unavailable ({error})")
        print()


if __name__ == "__main__":
    main()
