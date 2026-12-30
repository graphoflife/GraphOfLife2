def gifts():
    @loan| pay_back()
    @gifts-mind{
    # Everybody gives a part of what it can spare to the neighbours it likes.
    own = look_inside()
    each = look_around()
    given = {}
    for a in near:
        n = int(share(own[a]["gifts"], own[a]["hold"]) * (tokens[a] - 1))
        likes = {b: each[a, b]["gift"] for b in near[a] if each[a, b]["gift"] > 0}
        if n > 0 and likes:
            given[a] = portions(n, likes, lambda b: luck("gift", a, b))
    @}
    @gifts-kin{
    # Everybody gives a token to each poorer relative beside it. If it cannot spare so many, chance decides.
    given = {}
    for a in near:
        who = [b for b in near[a] if tokens[b] < tokens[a] and relatives(a, b)]
        some = sorted(who, key=lambda b: luck("gift", a, b))[:max(tokens[a] - 1, 0)]
        given[a] = dict.fromkeys(some, 1)
    @}
    @gifts-givers{
    # Everybody gives a token to each neighbour that gave to it last time. If it cannot spare so many, chance decides.
    given = {}
    for a in near:
        who = [b for b in near[a] if near[b][a]["gave"] > 0]
        some = sorted(who, key=lambda b: luck("gift", a, b))[:max(tokens[a] - 1, 0)]
        given[a] = dict.fromkeys(some, 1)
    @}
    @+"gave"{
    for a in near:
        for b in near[a]:
            near[a][b]["gave"] = 0
    @}
    for a, parts in given.items():
        for b, n in parts.items():
            @gifts-mind{
            if n == 0:
                continue
            @}
            tokens[a] -= n
            tokens[b] += n
            @+"gave"| near[a][b]["gave"] = n
            @+"idle"| use(a, b)
            @loan| debts.append((b, a, n, step + $loan))

def pay_back():
    # Loans that are due come back, as far as the debtor has tokens. Debts of the dead and to the dead are forgotten.
    alive = [debt for debt in debts if debt[0] in near and debt[1] in near]
    due = sorted((a, luck("gift", a, b), b, when, n) for a, b, n, when in alive if when <= step)
    debts[:] = [debt for debt in alive if debt[3] > step]
    paid = []
    for a, ticket, b, when, n in due:
        n = min(n, tokens[a])
        tokens[a] -= n
        paid.append((a, b, n))
    for a, b, n in paid:
        tokens[b] += n
        @+"idle"{
        if n > 0 and b in near[a]:
            use(a, b)
        @}

def share(a, b):
    # The part that the first of two answers gets.
    @nets| a, b = max(a, 0), max(b, 0)
    return a / (a + b) if a + b > 0 else 0.5

def portions(n, weights, ticket):
    # Shares out n tokens by weights. What does not divide goes by the largest rest, then to the lowest tickets.
    @real_weights{
    total = 0.0
    for weight in sorted(weights.values()):
        total += weight
    @}
    @!real_weights| total = sum(weights.values())
    exact = {a: weight / total * n for a, weight in weights.items()}
    parts = {a: int(x) for a, x in exact.items()}
    order = sorted(parts, key=lambda a: (parts[a] - exact[a], ticket(a)))
    for a in order[:n - sum(parts.values())]:
        parts[a] += 1
    return parts
