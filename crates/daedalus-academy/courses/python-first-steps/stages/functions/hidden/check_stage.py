import unittest
from temperature import to_fahrenheit, describe


class Stage(unittest.TestCase):
    def test_conversion(self):
        self.assertEqual(to_fahrenheit(0), 32)
        self.assertEqual(to_fahrenheit(100), 212)
        self.assertAlmostEqual(to_fahrenheit(-40), -40)

    def test_describe(self):
        self.assertEqual(describe(-1), "freezing")
        self.assertEqual(describe(0), "mild")
        self.assertEqual(describe(29.9), "mild")
        self.assertEqual(describe(30), "hot")


if __name__ == "__main__":
    unittest.main()
