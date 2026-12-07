import unittest
from bank import Account


class Stage(unittest.TestCase):
    def test_flow(self):
        a = Account("Ada", 10)
        a.deposit(5)
        a.withdraw(12)
        self.assertEqual(a.balance, 3)

    def test_refuses(self):
        a = Account("Bob")
        with self.assertRaises(ValueError):
            a.withdraw(1)
        with self.assertRaises(ValueError):
            a.deposit(0)
        with self.assertRaises(ValueError):
            a.withdraw(-2)
        self.assertEqual(a.balance, 0)


if __name__ == "__main__":
    unittest.main()
