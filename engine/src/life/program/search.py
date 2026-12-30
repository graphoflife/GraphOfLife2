@when !meets_anybody
def search():
    # Agents walk along links and look for a new neighbour.
    @seekers-mind| own = look_inside()
    @seekers-mind&talk| look_around()  # they only write to each other
    @search_turns-together| trips = []
    @!search_turns-together/search-scarce| for a in <<turns|search_turns>>:
    @search_turns-together&!search-scarce| for a in near:
        <<seeks>>
        @search_turns-together&path&!instead-mind| trips.append((a, *walk(a)))
        @search_turns-together&instead-mind{
        path, met = walk(a)
        trips.append((a, path, met, met and $about_first["cut"] > 0))
        @}
        @search_turns-together&!path| trips.append((a, walk(a)))
        @!search_turns-together{
        @path| path, met = walk(a)
        @instead-mind| leaves = met and $about_first["cut"] > 0
        @!path| met = walk(a)
        <<fares>>
        <<arrive>>
        @}
    @search_turns-together&fare-paid{
    for $trip in trips:
        <<fares>>
    @}
    @search_turns-together{
    @path| for $trip in trips:
    @!path| for a, met in trips:
        <<arrive>>
    @}

@when meets_anybody
def search():
    # Agents look for a new neighbour, anywhere in the world.
    @seekers-mind| own = look_inside()
    @seekers-mind&talk| look_around()  # they only write to each other
    names = sorted(near)
    @search_turns-together| pairs = []
    @!search_turns-together/search-scarce| for a in <<turns|search_turns>>:
    @search_turns-together&!search-scarce| for a in near:
        <<seeks>>
        met = pick(names, luck("walk", a, 0))
        if welcome(a, met):
            @search_turns-together| pairs.append((a, met))
            @!search_turns-together| <<new_link>>
    @search_turns-together{
    for a, met in pairs:
        @simple_links{
        if met not in near[a]:
            tie(a, met)
        @}
        @!simple_links| <<link|a|a|met|>>
    @}

@partial new_link
@simple_links| tie(a, met)
@!simple_links| <<link|a|a|met|>>

@partial seeks
@seekers-mind{
if own[a]["seek"] <= 0:
    continue
@}
@seekers-losers{
if gain[a] >= 0:
    continue
@}
@seekers-lonely{
if near[a]:
    continue
@}
@seek_rate{
if unit(luck("seek", a, 0)) >= $seek_rate:
    continue
@}

@partial fares
@fare-paid{
for b in path:
    tokens[a] -= 1
    <<owe_other|1|a|b>>
@}

@partial arrive
@!instead&simple_links{
if met and met not in near[a]:
    tie(a, met)
@}
@!instead&!simple_links{
if met:
    <<link|a|a|met|>>
@}
@instead-mind&simple_links{
if met and met not in near[a] and (not leaves or path[0] in near[a]):
    if leaves:
        cut(a, path[0])  # its mind gives up the link that it went over
    tie(a, met)
@}
@instead-mind&!simple_links{
if met and leaves:
    <<instead|a|a|met|a|path[0]>>  # its mind gives up the link that it went over
elif met:
    <<link|a|a|met|>>
@}
@instead-yes&simple_links{
if met and met not in near[a] and path[0] in near[a]:
    cut(a, path[0])  # it gives up the link that it went over
    tie(a, met)
@}
@instead-yes&!simple_links{
if met:
    <<instead|a|a|met|a|path[0]>>
@}

def walk(a):
    @finds-walk| # Each step goes along a link by chance. At the end it meets who is there.
    @finds-look| # Each step goes along a link by chance, until it meets a stranger who suits.
    @finds-steer| # Each step goes to the one its mind likes most, never back, until it meets a stranger who suits.
    @way-few&fare-limit| far = min($way, tokens[a])  # no farther than it has tokens
    @way-few&fare-paid| far = min($way, tokens[a] - 1)  # each step costs a token, and it keeps one
    @!way-few&!fare-paid| far = tokens[a]
    @!way-few&fare-paid| far = tokens[a] - 1  # each step costs a token, and it keeps one
    @path| here, path = a, []
    @!path| here = a
    @finds-steer| seen = {a}
    @way-few&fare-free| for k in range($way):
    @!way-few/!fare-free| for k in range(far):
        @finds-steer{
        ways = [b for b in near[here] if b not in seen]
        if not ways:
            break
        here = max(ways, key=lambda b: ($about_ab["meet"], luck("walk", a, b)))
        seen.add(here)
        @}
        @!finds-steer{
        if not near[here]:
            break
        here = pick(sorted(near[here]), luck("walk", a, mix2(1, k)))
        @}
        @path| path.append(here)
        @!finds-walk{
        if welcome(a, here):
            @path| return path, here
            @!path| return here
        @}
    @finds-walk&path| return path, here if welcome(a, here) else None
    @finds-walk&!path| return here if welcome(a, here) else None
    @!finds-walk&path| return path, None
    @!finds-walk&!path| return None

def welcome(a, b):
    @consent-nobody| # Whether it is a stranger.
    @consent-nobody| return b != a and b not in near[a]
    @!consent-nobody{
    # Whether it is a stranger, and minds agree.
    if b == a or b in near[a]:
        return False
    @}
    @consent-seeker| return $about_ab["meet"] > 0
    @consent-other| return $about_ba["meet"] > 0
    @consent-both| return $about_ab["meet"] > 0 and $about_ba["meet"] > 0
