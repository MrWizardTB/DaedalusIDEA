"""A tiny bank account."""


class Account:
    def __init__(self, owner, balance=0):
        self.owner = owner
        self.balance = balance

    def deposit(self, amount):
        # TODO: refuse amounts <= 0 with ValueError, else add to the balance
        pass

    def withdraw(self, amount):
        # TODO: refuse amounts <= 0 or above the balance with ValueError
        pass
