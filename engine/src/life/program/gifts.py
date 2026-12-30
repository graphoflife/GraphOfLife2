def gifts():
    @loan| pay_back()
    @gifts-mind{
    # Agents give a part of what they can spare to the neighbours they like.
    own = look_inside()
    each = look_around()
    @}
    @gifts-kin| # Agents give a token to each poorer relative beside them. If they cannot spare so many, chance decides.
    @gifts-givers| # Agents give a token to each neighbour that gave to them last time. If they cannot spare so many, chance decides.
    @gift_turns-together{
    given = {}
    for a in near:
        <<gift>>
        given[a] = parts
    @+"gave"{
    for a in near:
        for b in near[a]:
            near[a][b]["gave"] = 0
    @}
    for a, parts in given.items():
        <<hand_over>>
    @}
    @!gift_turns-together{
    for a in <<turns|gift_turns>>:
        <<gift>>
        @+"gave"{
        for b in near[a]:
            near[a][b]["gave"] = 0
        @}
        <<hand_over>>
    @}

@partial gift
@gifts-mind{
n = int(share(own[a]["gifts"], own[a]["hold"]) * (tokens[a] - 1))
likes = {b: each[a, b]["gift"] for b in near[a] if each[a, b]["gift"] > 0}
parts = portions(n, likes, lambda b: luck("gift", a, b)) if n > 0 and likes else {}
@}
@gifts-kin| who = [b for b in near[a] if tokens[b] < tokens[a] and relatives(a, b)]
@gifts-givers| who = [b for b in near[a] if near[b][a]["gave"] > 0]
@!gifts-mind| parts = dict.fromkeys(sorted(who, key=lambda b: luck("gift", a, b))[:max(tokens[a] - 1, 0)], 1)

@partial hand_over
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
    @gift_turns-together| settle_debts(due)
    @!gift_turns-together{
    for debtor in <<turns|gift_turns|{debt[0] for debt in due}>>:
        settle_debts([debt for debt in due if debt[0] == debtor])
    @}

def settle_debts(due):
    # All of these pay, and then all get what is theirs.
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
