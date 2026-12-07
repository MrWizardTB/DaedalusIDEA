"""Temperature helpers."""


def to_fahrenheit(celsius):
    """Degrees Celsius to Fahrenheit."""
    return celsius * 9 / 5 + 32


def describe(celsius):
    """'freezing' below 0, 'hot' from 30 up, otherwise 'mild'."""
    if celsius < 0:
        return "freezing"
    if celsius >= 30:
        return "hot"
    return "mild"
