ALL = 2**64 - 1  # luck is made of numbers with 64 bits

# Each rule has luck of its own.
LUCK = {$lucks}

def mix(z):
    # Stirs a number so well that what comes out looks like chance.
    z = (z + 0x9E3779B97F4A7C15) & ALL
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & ALL
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & ALL
    return z ^ (z >> 31)

def mix2(a, b):
    return mix(a ^ mix(b))

def luck(rule, a, b):
    # A number by chance. It hangs only on the moment, the rule and two names (or other numbers).
    return mix2(mix2(moment ^ LUCK[rule], a), b)

def unit(dice):
    # Makes a number between 0 and 1 of it.
    return (dice >> 11) / 2**53

def below(dice, n):
    # Makes a whole number below n of it.
    return ((dice >> 32) * n) >> 32

def pick(some, dice):
    return some[below(dice, len(some))]

def another(now, n, dice):
    # Another one of the numbers below n.
    return (now + 1 + below(dice, n - 1)) % n

def some_of(n, chance, dice):
    # How many of n tokens are hit, if each is hit with this chance. Each token draws a number between 0 and 1, bit by
    # bit, and is hit if that is below the chance. With each bit half of those that are still open are decided.
    hit = bit = 0
    while n > 0 and chance > 0:
        zeros = heads(n, mix2(dice, bit))
        chance *= 2
        bit += 1
        if chance >= 1:
            chance -= 1
            hit += zeros
            n -= zeros
        else:
            n = zeros
    return hit

def heads(n, dice):
    # How many of n coins show heads. One number holds 64 coins.
    shown = 0
    for k in range(0, n, 64):
        coins = mix2(dice, k // 64) & (2 ** min(n - k, 64) - 1)
        shown += bin(coins).count("1")
    return shown
