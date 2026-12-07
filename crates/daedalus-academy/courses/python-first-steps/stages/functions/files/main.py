from temperature import to_fahrenheit, describe

if __name__ == "__main__":
    for c in (-5, 18, 31):
        print(c, "C =", to_fahrenheit(c), "F:", describe(c))
