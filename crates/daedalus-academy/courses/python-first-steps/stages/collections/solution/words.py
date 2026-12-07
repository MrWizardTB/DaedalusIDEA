"""Counting words."""


def word_frequencies(text):
    """A dict of lower-cased word -> how often it appears."""
    counts = {}
    for word in text.lower().split():
        counts[word] = counts.get(word, 0) + 1
    return counts


def top_words(text, n):
    """The n most frequent words, most frequent first (ties: alphabetical)."""
    counts = word_frequencies(text)
    ranked = sorted(counts.items(), key=lambda pair: (-pair[1], pair[0]))
    return [word for word, _ in ranked[:n]]
