def deaths():
    # Who has nothing left dies$also_dies.
    @buys_life-mind| own = look_inside()
    @buys_life-mind&talk| look_around()  # they only write to each other
    @!to_ground| dead = {a for a in near if tokens[a] == 0}
    @to_ground| dead = {a for a in near if tokens[a] == 0 and ground[a] == 0}
    @disaster{
    @after_deaths| if near and unit(luck("disaster", 0, 0)) < $disaster:
    @!after_deaths| if unit(luck("disaster", 0, 0)) < $disaster:
        # A disaster strikes a place, and all who are near.
        dice = luck("disaster", 0, 1)
        struck = {min(near, key=lambda a: mix2(dice, a))}
        for k in range($radius):
            struck |= {b for a in struck for b in near[a]}
        dead |= struck
    @}
    @asked{
    @gap-clean&by_chance| asked = {a for a in near if unit(luck("die", a, 0)) < $by_chance}
    @gap-clean&!by_chance| asked = set()
    @!gap-clean&by_chance| dead |= {a for a in near if unit(luck("die", a, 0)) < $by_chance}
    @oldest&!buys_life| $doomed |= {a for a in near if step - born[a] > $oldest}
    @oldest&buys_life{
    for a in near:
        @gap-clean| if step - born[a] > $oldest and a not in dead and a not in asked:
        @!gap-clean| if step - born[a] > $oldest and a not in dead:
            # Another step costs a token, and nobody pays with its last one.
            @!buys_life-mind| if tokens[a] > 1:
            @buys_life-mind| if tokens[a] > 1 and own[a]["live"] > 0:
                tokens[a] -= 1
                <<owe|dead_to|1|a|0>>
            else:
                $doomed.add(a)
    @}
    @gap-clean| dead |= without_trace(dead, asked - dead)
    @}
    let_die(dead)
    @hangers{
    # Who only hangs on dies. Of two who hang on each other only the poorer one goes.
    hanging = {a for a in near if hangs_on(a)}
    let_die({a for a in hanging if not any(poverty(b) < poverty(a) for b in near[a] if b in hanging)})
    @}
    @pieces-small{
    # Small pieces die.
    let_die({a for piece in groups(near) if len(piece) <= $small for a in piece})
    @}
    @pieces-largest{
    # Only the largest piece lives.
    largest = max(groups(near), key=lambda piece: (len(piece), luck("die", min(piece), 3)), default=set())
    let_die(set(near) - largest)
    @}

def hangs_on(a):
    @hangers-leaves| # Whether it has only one link.
    @hangers-leaves| return len(near[a]) == 1
    @hangers-passages{
    # Whether it has only one link, or only stands between two strangers and is poorer than both.
    if len(near[a]) == 2:
        b, c = near[a]
        return b not in near[c] and poverty(a) < min(poverty(b), poverty(c))
    return len(near[a]) == 1
    @}

def poverty(a):
    # The poorest have the lowest. Of two as poor luck decides.
    return tokens[a], luck("die", a, 1)

def groups(who):
    # Those of them who hang together over links stand in one group.
    left, found = set(who), []
    while left:
        group, wave = set(), {min(left)}
        while wave:
            group |= wave
            left -= wave
            wave = {b for a in wave for b in near[a] if b in left}
        found.append(group)
    return found

@when gap-open
def let_die(dead):
    # Their links end with them.
    <<last_words>>
    for a in sorted(dead):
        bury(a)

@when !gap-open
def let_die(dead):
    # All go at once. Those who were linked leave one gap together, and then the gaps close.
    <<last_words>>
    gaps = []
    for group in groups(dead):
        beside = {b for a in group for b in near[a]} - dead
        @gap-mind{
        # Whom one of the dead liked most comes first.
        will = {b: max(graves[a][b] for a in group if b in graves[a]) for b in beside}
        gaps.append((min(group), sorted(beside, key=lambda b: (-will[b], luck("gap", min(group), b)))))
        @}
        @!gap-hands&!gap-mind| gaps.append((min(group), sorted(beside, key=lambda b: luck("gap", min(group), b))))
        @gap-hands{
        # Those who are linked among themselves stand in one team, and the one with the fewest links joins for all.
        teams = sorted(groups(beside), key=lambda team: min(luck("gap", min(group), b) for b in team))
        gaps.append((min(group), [min(team, key=lambda b: (len(near[b]), b)) for team in teams]))
        @}
    @gaps-scarce| gaps.sort(key=lambda gap: luck("gap", gap[0], 0))  # two gaps may want the same room
    for a in sorted(dead):
        bury(a)
    @gap-hands/gap-chain{
    for name, beside in gaps:
        @gap-hands| # They join hands in a ring.
        @gap-hands| for a, b in zip(beside, beside[1:] + beside[:1]):
        @gap-chain| # They join hands in a chain.
        @gap-chain| for a, b in zip(beside, beside[1:]):
            @price| <<link|a|a|b|(a, b)>> or <<link|b|a|b|(a, b)>>  # one of them pays
            @!price&!simple_links| <<link|a|a|b|(a, b)>>
            @simple_links{
            @gap-hands| if a != b and b not in near[a]:
            @gap-chain| if b not in near[a]:
                tie(a, b)
            @}
    @}
    @gap-heir/gap-clean/gap-mind{
    @gap-heir| heirs = [(max(beside, key=tokens.get), beside) for name, beside in gaps if beside]
    @gap-mind| heirs = [(beside[0], beside) for name, beside in gaps if beside]
    @gap-clean| heirs = [(quiet_heir(beside), beside) for name, beside in gaps if beside]
    for heir, beside in heirs:
        # The heir takes over all links.
        for b in beside:
            @simple_links{
            if b != heir and b not in near[heir]:
                tie(heir, b)
            @}
            @!simple_links| <<link|heir|heir|b|(heir, b)>>
    @}

@partial last_words
@wills{
for a in dead:
    graves[a] = {b: $about_ab["gift"] for b in near[a]}  # how much it likes those who stay behind
@}

def quiet_heir(beside):
    # Who brings no strangers together, and of these who needs the fewest new links.
    return min(beside, key=lambda a: (not quiet(a, beside), -sum(b in near[a] for b in beside)))

def quiet(a, beside, gone=None):
    # Whether it could take over all links and bring no strangers together: whoever around the gap shares a friend elsewhere
    # with it is linked with it already.
    friends = [x for x in near[a] if x != gone and x not in beside]
    return all(b == a or b in near[a] for x in friends for b in beside if b in near[x])

def without_trace(dead, asked):
    # Of those who would die of age or by chance, those who leave no trace: the neighbours hang together without them, and
    # one of the neighbours can take over quietly.
    asked = {
        a for a in asked if not near[a]
        or len(groups(near[a])) == 1 and any(quiet(b, near[a], a) for b in near[a])
    }
    # Two gaps side by side could spoil each other. So of all within two links of each other only one dies, by luck.
    ticket = {**dict.fromkeys(dead, 0), **{a: luck("die", a, 2) for a in asked}}
    lowest = {a: min(ticket.get(b, ALL) for b in [a, *near[a]]) for a in near}
    return {a for a in asked if min(lowest[b] for b in [a, *near[a]]) == ticket[a]}

def bury(a):
    # An agent goes, and its links end.
    @+springs{
    if a in springs:
        # Its richest neighbour has the spring now.
        heir = max(near[a], key=lambda b: (tokens[b], luck("settle", a, b)), default=None)
        springs[:] = [heir if place == a else place for place in springs]
    @}
    @+graves&!wills| graves[a] = list(near[a])
    for b in list(near[a]):
        cut(a, b)
    @dead_tokens| <<owe|dead_to|tokens[a]|a|0>>
    @dead_ground| <<owe_ground|ground[a]|a>>
    for facts in $dicts:
        facts.pop(a, None)

@when !change-mistake
def minds_change():
    @change-richest| # Now and then somebody takes over a copy of the mind of its richest neighbour.
    @change-mind| # Now and then somebody takes over a copy of the mind of the neighbour it likes most, if it likes any.
    @change-mind| each = look_around()
    new = {}
    for a in near:
        @!always_change{
        if unit(luck("living", a, 0)) >= $living:
            continue
        @}
        @change-richest| b = max(near[a], key=lambda b: (tokens[b], luck("living", a, b)), default=None)
        @change-mind{
        liked = [b for b in near[a] if each[a, b]["learn"] > 0]
        b = max(liked, key=lambda b: (each[a, b]["learn"], luck("living", a, b)), default=None)
        @}
        if b:
            new[a] = <<copy|mind[b]|luck("copy", a, b)>>
    mind.update(new)

@when change-mistake
def minds_change():
    # Living minds change by themselves.
    for a in near:
        @always_change| mind[a] = mind[a].changed(luck("living", a, 1))
        @!always_change{
        if unit(luck("living", a, 0)) < $living:
            mind[a] = mind[a].changed(luck("living", a, 1))
        @}
