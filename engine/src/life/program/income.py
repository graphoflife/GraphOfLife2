def eat():
    @bite-all| # Everybody picks up all that lies at its place.
    @bite-one| # Everybody picks up one token that lies at its place.
    @bite-mind| # Everybody picks up one token that lies at its place, if its mind says so.
    @bite-mind| own = look_inside()
    @bite-mind&talk| look_around()  # they only write to each other
    for a in near:
        @bite-all{
        tokens[a] += ground[a]
        ground[a] = 0
        @}
        @bite-one| if ground[a] > 0:
        @bite-mind| if ground[a] > 0 and own[a]["eat"] > 0:
            @!bite-all{
            ground[a] -= 1
            tokens[a] += 1
            @}

def income():
    # Tokens come and go.
    @regrow| regrow()
    @tax-each{
    for a in near:
        @tax_owed{
        n = min(tokens[a], 1)
        tokens[a] -= n
        <<owe|tax_to|n|a>>
        @}
        @!tax_owed| tokens[a] -= min(tokens[a], 1)
    @}
    @tax-wear{
    for a in near:
        n = some_of(tokens[a], 1 / $wear, luck("tax", a, 0))
        tokens[a] -= n
        <<owe|tax_to|n|a>>
    @}
    @tax-mind{
    own = look_inside()
    @talk| look_around()  # they only write to each other
    for a in near:
        if own[a]["pay"] > 0 and tokens[a] > 1:
            tokens[a] -= 1
            <<owe|tax_to|1|a>>
    @}
    @new_tokens| new_tokens()

def new_tokens():
    @+reserve| # New tokens come out of what has left the world. If that is not enough, they are made anew.
    @!+reserve| # New tokens come into the world.
    @+reserve{
    global reserve
    reserve = max(reserve - $new_tokens, 0)
    @}
    @income_to-ground{
    names = sorted(near)
    @after_deaths{
    if not names:
        return
    @}
    for k in range($new_tokens):
        ground[pick(names, luck("new", k, 0))] += 1
    @}
    @!income_to-ground| <<owe|income_to|$new_tokens|0>>

def regrow():
    # Each token on the ground brings another one out of the reserve now and then, at its place or next to it.
    global reserve
    grows = {a: some_of(ground[a], $regrow, luck("regrow", a, 0)) for a in near}
    if sum(grows.values()) > reserve:
        # Not enough is left for all, so chance decides.
        tickets = sorted((luck("regrow", a, 2**32 + k), a) for a in near for k in range(grows[a]))
        grows = Counter(a for ticket, a in tickets[:reserve])
    for a, n in grows.items():
        reserve -= n
        beside = sorted(near[a])
        away = some_of(n, 0.5, luck("regrow", a, 2 * 2**32)) if beside else 0
        ground[a] += n - away
        for k in range(away):
            ground[pick(beside, luck("regrow", a, 3 * 2**32 + k))] += 1
