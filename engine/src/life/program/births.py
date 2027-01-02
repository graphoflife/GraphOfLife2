@when birth_turns-together
def births():
    # Everybody plans first, by what is there. Then all children are born.
    @births-own| own = look_inside()
    @births-each| each = look_around()
    @births-look&talk&!births-each| look_around()  # they only write to each other
    plans = []
    @births-scarce| for a in <<turns|birth_turns>>:
    @!births-scarce| for a in near:
        <<plan>>
        plans.append(($plan))
    @offered-fair{
    # Of two neighbours who would divide at once only the one whose turn comes first does.
    turn = {plan[0]: k for k, plan in enumerate(plans)}
    plans = [plan for k, plan in enumerate(plans) if all(turn.get(b, k) >= k for b in near[plan[0]])]
    @}
    @mate-parents&mate_counts| having = {a for a, *what in plans}  # who has a child now
    @mate_counts| mates = {a: second_parent($mate_args) for a, *what in plans}
    @births-two_loops{
    for a, dowry$and_what in plans:
        tokens[a] -= dowry
    @}
    @mate_pays{
    extra = {}
    for a, dowry$and_what in plans:
        # The other parent gives as much, if it can and keeps a token$and_likes.
        mate = mates[a]
        @!mate_pays-mind| extra[a] = dowry if mate and tokens[mate] > dowry else 0
        @mate_pays-mind| extra[a] = dowry if mate and tokens[mate] > dowry and $says_gift > 0 else 0
        if extra[a] > 0:
            tokens[mate] -= dowry
    @}
    for $plan in plans:
        @!births-two_loops| tokens[a] -= dowry
        @mate_counts| mate = mates[a]
        @mate_pays| dowry += extra[a]
        <<birth>>

@when !birth_turns-together
def births():
    # One after another, and each sees what those before it did.
    @births-own| own = look_inside()
    @births-each| each = look_around()
    @births-look&talk&!births-each| look_around()  # they only write to each other
    @mate-parents&mate_counts| having = set()  # who has a child now
    for a in <<turns|birth_turns>>:
        <<plan>>
        @mate-parents&mate_counts| having.add(a)
        @mate_counts| mate = second_parent($mate_args)
        tokens[a] -= dowry
        @mate_pays{
        @!mate_pays-mind| if mate and tokens[mate] > dowry:
        @mate_pays-mind| if mate and tokens[mate] > dowry and $says_gift > 0:
            # The other parent gives as much, if it can and keeps a token$and_likes.
            tokens[mate] -= dowry
            dowry *= 2
        @}
        <<birth>>

def second_parent($mate_args):
    @second-any| # One of its neighbours by chance.
    @second-any| return min(near[a], key=lambda b: luck("mate", a, b), default=None)
    @second-richest| # Its richest neighbour.
    @second-richest| return max(near[a], key=lambda b: (tokens[b], luck("mate", a, b)), default=None)
    @second-mind{
    # The neighbour it likes most, if it likes any.
    liked = [b for b in near[a] if $says_mate > 0]
    return max(liked, key=lambda b: ($says_mate, luck("mate", a, b)), default=None)
    @}
    @mate-parents| # One of its neighbours by chance, of those that have a child now.
    @mate-parents| return min((b for b in near[a] if b in having), key=lambda b: luck("mate", a, b), default=None)

@partial plan
@births-enough{
if tokens[a] < 2 * (len(near[a]) + 1):
    continue  # it has not enough for two
@}
@births-mind{
if own[a]["breed"] <= 0:
    continue
@}
@births-won{
if gain[a] <= 0:
    continue
@}
@births-crowded{
if any(len(near[b]) > len(near[a]) for b in near[a]):
    continue
@}
@dowry-least| dowry = min($least_child, tokens[a] - 1)
@dowry-half&one_is_enough| dowry = tokens[a] // 2
@dowry-half&!one_is_enough| dowry = min(max(tokens[a] // 2, $least_child), tokens[a] - 1)
@dowry-either{
# As few as a child needs, or half.
dowry = max(tokens[a] // 2, $least_child) if own[a]["give"] > own[a]["hold"] else $least_child
dowry = min(dowry, tokens[a] - 1)
@}
@dowry-gain&!births-won{
if gain[a] <= 0:
    continue
@}
@dowry-gain&one_is_enough| dowry = min((gain[a] + 1) // 2, tokens[a] - 1)
@dowry-gain&!one_is_enough| dowry = min(max((gain[a] + 1) // 2, $least_child), tokens[a] - 1)
@dowry-any&parent_keeps| dowry = min(int(share(own[a]["give"], own[a]["hold"]) * tokens[a]), tokens[a] - 1)
@dowry-any&!parent_keeps| dowry = int(share(own[a]["give"], own[a]["hold"]) * tokens[a])
@dowry-most| dowry = tokens[a] - 1
@!dowry-sure{
if dowry < $least_child:
    continue
@}
@offers-sorted&!few| offers = sorted(near[a], key=lambda b: luck("offer", a, b))
@offers&!offers-sorted&!offered-mind| offers = list(near[a])
@offers&!offers-sorted&offered-mind| offers = [b for b in near[a] if $says_child > 0]
@offered-half| offers = offers[:(len(offers) + 1) // 2]
@offered-nobody&by_chance_too&limited| offers = [b for b in offers if has_room(b)][:$by_chance_too]
@few| offers = sorted(near[a], key=lambda b: luck("offer", a, b))[:$by_chance_too]
@offered-mind&offers-sorted&!by_chance_too| offers = [b for b in offers if $says_child > 0]
@offered-mind&by_chance_too{
liked = [b for b in offers if $says_child > 0]
@limited| others = [b for b in offers if b not in liked and has_room(b)]
@!limited| others = [b for b in offers if b not in liked]
offers = [b for b in offers if b in liked or b in others[:$by_chance_too]]
@}
@offered-border| offers, handed = far_half(offers)
@offered-fair{
@simple_links| halves = fair_halves(offers)
@!simple_links{
most = len(near[a]) + 1  # how many links the child can pay for and has room for
@price&birth_payer-child| most = min(most, (dowry - 1) // $price)
@price&birth_payer-parent| most = min(most, (tokens[a] - dowry - 1) // $price)
@price&birth_payer-mind| most = min(most, ((tokens[a] - dowry if own[a]["treat"] > 0 else dowry) - 1) // $price)
@room&!price| most = min(most, dowry)
@room&price&birth_payer-child| most = min(most, dowry // (1 + $price))
@room&price&birth_payer-parent| most = min(most, dowry)
@room&price&birth_payer-mind| most = min(most, dowry if own[a]["treat"] > 0 else dowry // (1 + $price))
@most_links| most = min(most, $most_links)
@with_parent-yes| most -= 1
@with_parent-mind| most -= own[a]["bind"] > 0
halves = fair_halves(offers, most)
@}
if not halves:
    continue
offers, handed = halves
@}
@given-mind&offers| handed = [b for b in offers if $says_hand > 0]
@room_check{
@!with_parent-mind| if not room_for_child($room_args):
@with_parent-mind| if own[a]["bind"] > 0 and not room_for_child($room_args):
    continue
@}

@partial birth
child = luck("birth", a, 0) | 1
appear(child, dowry)
@+bred| bred[a] = step
@+parents&mate| parents[child] = (a, mate) if mate else (a,)
@+parents&!mate| parents[child] = (a,)
@+mind&mate{
@!mistakes| mind[child] = mixed_mind(mind[a], mind[mate], luck("mate", a, 0)) if mate else mind[a]
@mistakes| its_mind = mixed_mind(mind[a], mind[mate], luck("mate", a, 0)) if mate else mind[a]
@mistakes| mind[child] = <<copy|its_mind|luck("copy", a, 0)>>
@}
@+mind&!mate| mind[child] = <<copy|mind[a]|luck("copy", a, 0)>>
@birth_payer-mind| payer = a if own[a]["treat"] > 0 else child  # who pays for its links
@with_parent-yes&simple_links| tie(a, child)
@with_parent-yes&!simple_links&!retry| <<link|$payer|a|child|>>
@with_parent-mind&!retry{
if own[a]["bind"] > 0:
    @simple_links| tie(a, child)
    @!simple_links| <<link|$payer|a|child|>>
@}
@with_parent-yes&retry| linked = <<link|$payer|a|child|>>
@with_parent-mind&retry| linked = own[a]["bind"] <= 0 or <<link|$payer|a|child|>>
@offers{
for b in offers:
    @!hands&simple_links| tie(b, child)
    @!hands&!simple_links| <<link|$payer|b|child|>>
    @hands_some| if b in handed:
    @hands_all&simple_links| if b in near[a]:  # else the other parent handed this link over
        @hands_some&simple_links{
        if b in near[a]:  # else the other parent handed this link over
            cut(a, b)
            tie(b, child)
        @}
        @hands_all&simple_links{
        cut(a, b)
        tie(b, child)
        @}
        @hands_some&!simple_links| <<instead|$payer|b|child|a|b>>
    @hands_all&!simple_links| <<instead|$payer|b|child|a|b>>
    @hands_some{
    else:
        @simple_links| tie(b, child)
        @!simple_links| <<link|$payer|b|child|>>
    @}
    @retry| linked = linked or <<link|$payer|a|child|>>  # there may be room now
@}

def said(a, b, each):
    # Minds spoke when the phase began. Only about new neighbours they are asked now.
    return each[a, b] if (a, b) in each else $about_ab

@when room_check
def room_for_child($room_params):
    # Whether parent and child can be linked, else the child would be born apart from everybody.
    @price&birth_payer-child| child, parent = dowry - $price, tokens[a] - dowry
    @price&birth_payer-parent| child, parent = dowry, tokens[a] - dowry - $price
    @birth_payer-mind{
    treats = own[a]["treat"] > 0  # the parent pays
    child, parent = dowry - $price * (not treats), tokens[a] - dowry - $price * treats
    @}
    @price&!limited| return child > 0 and parent > 0
    @price&limited{
    if child < 1 or parent < 1:
        return False
    @}
    @limited{
    @hands{
    @!price&room| child = dowry
    many = len(near[a]) + 1 - min(len(handed), $child_most - 1)  # what it hands over makes room
    @}
    @!hands| many = len(near[a]) + 1
    @!price&room| parent = tokens[a] - dowry
    return many <= $parent_most
    @}

def far_half(who):
    # Parts the neighbours in two halves. The near one grows from an outer end, always by the one that brings the fewest
    # new ones to the border. The border are those beside the near half. The child gets the far half and the border.
    circle = {a: {b for b in who if b in near[a]} for a in who}
    far, border, grown = set(who), set(), set()
    while len(grown) < len(far):
        if not grown:
            chosen = outer_end(who, circle)
        elif border:
            chosen = min(border, key=lambda a: (len(circle[a] & far), who.index(a)))
        else:
            chosen = min(far, key=who.index)
        grown.add(chosen)
        border = (border | circle[chosen] & far) - {chosen}
        far -= border | {chosen}
    return [a for a in who if a not in grown], far

@when simple_links
def fair_halves(who):
    <<fair_halves>>

@when !simple_links
def fair_halves(who, most):
    <<fair_halves>>

@partial fair_halves
# Parts the neighbours with care, or not at all. The near half grows from one of them, always by the one that brings the
# fewest new ones to the border. Of all fair borders the one with the most equal halves counts.
circle = {a: {b for b in who if b in near[a]} for a in who}
best, halves = ALL, None
for chosen in who[:32]:
    far, border, grown = set(who), set(), set()
    while True:
        grown.add(chosen)
        border = (border | circle[chosen] & far) - {chosen}
        far -= border | {chosen}
        uneven = abs(len(far) - len(grown))
        if not far or not border or uneven >= best and len(grown) > len(far):
            break
        @simple_links| if uneven < best and is_fair(border, far, circle):
        @!simple_links| if uneven < best and len(border) + len(far) <= most and is_fair(border, far, circle):
            best, halves = uneven, ([a for a in who if a not in grown], set(far))
        chosen = min(border, key=lambda a: (len(circle[a] & far), who.index(a)))
return halves

def is_fair(border, far, circle):
    # Everybody on the border knows equally many of the others there, but not all of them, and somebody in the far half.
    # And the far half hangs together.
    @limited{
    if not all(has_room(a) for a in border):
        return False
    @}
    know = {len(circle[a] & border) for a in border}
    return len(know) == 1 and know != {len(border) - 1} and all(circle[a] & far for a in border) and len(groups(far)) == 1

def outer_end(who, circle):
    # Who is farthest from the first one, over links among them.
    seen, wave = set(), {who[0]}
    while wave:
        seen |= wave
        last = wave
        wave = {b for a in wave for b in circle[a]} - seen
    return min(set(who) - seen or last, key=who.index)
