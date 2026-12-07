import unittest
from words import word_frequencies, top_words


class Stage(unittest.TestCase):
    def test_frequencies(self):
        self.assertEqual(word_frequencies("The cat the hat"), {"the": 2, "cat": 1, "hat": 1})
        self.assertEqual(word_frequencies(""), {})

    def test_top(self):
        text = "b a c a b a d"
        self.assertEqual(top_words(text, 2), ["a", "b"])
        self.assertEqual(top_words("x y", 5), ["x", "y"])


if __name__ == "__main__":
    unittest.main()
