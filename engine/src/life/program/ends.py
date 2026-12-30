def ends():
    @ends-never&!cuts| # Links never end. They only remember since when nothing went over them.
    @ends-unused&!cuts| # Links that nothing went over for some time may end.
    @ends-unused&cuts| # Links that nothing went over for some time may end, and those that minds want to cut.
    @ends-never&cuts| # Links that minds want to cut may end.
    @pays&!cuts| # Links for which nobody pays may end.
    @pays&cuts| # Links for which nobody pays may end, and those that minds want to cut.
    @+"idle"{
    for a in near:
        for b in near[a]:
            @idle_far| near[a][b]["idle"] = min(near[a][b]["idle"] + 1, 255)
            @!idle_far| near[a][b]["idle"] += 1
    @}
    @!ends-never/cuts{
    @cuts/pays| each = look_around()
    @!pays{
    links = [(a, b) for a in near for b in near[a] if a < b]
    @ends-unused&!cuts| asked = [(a, b) for a, b in links if near[a][b]["idle"] > $unused_for]
    @ends-unused&cuts| asked = [(a, b) for a, b in links if near[a][b]["idle"] > $unused_for or unwanted(a, b, each)]
    @ends-never| asked = [(a, b) for a, b in links if unwanted(a, b, each)]
    @}
    @pays{
    # Everybody offers a token for each link it wants to keep, the most wanted first, as far as it can spare tokens.
    @!upkeep_turns-together| # One after another does, and not for a link that is paid for already.
    offers = {}
    @upkeep_turns-together| for a in near:
    @!upkeep_turns-together| for a in <<turns|upkeep_turns>>:
        wants = [b for b in near[a] if each[a, b]["keep"] > 0$costs]
        @!upkeep_turns-together| wants = [b for b in wants if a not in offers.get(b, ())]
        wants.sort(key=lambda b: (-each[a, b]["keep"], luck("end", a, b)))
        offers[a] = wants[:max(tokens[a] - 1, 0)]
    asked = []
    for a, b in [(a, b) for a in near for b in near[a] if a < b]:
        @costs{
        if not costs($costs_args):
            @cuts{
            if unwanted(a, b, each):
                asked.append((a, b))
            @}
            continue
        @}
        payers = [x for x, y in ((a, b), (b, a)) if y in offers[x]]
        if payers:
            @upkeep_turns-together{
            # If both would pay, one of them by luck does.
            payer = payers[-1] if luck("end", a, b) & 1 else payers[0]
            @}
            @!upkeep_turns-together| payer = payers[0]
            tokens[payer] -= 1
            <<owe|upkeep_to|1|payer|a if payer == b else b>>
        else:
            asked.append((a, b))
    @}
    @!needs_shared{
    for a, b in asked:
        cut(a, b)
    @}
    @needs_shared&!end_turns-together{
    # One after another. It goes if its ends still share $shared_text.
    for a, b in sorted(asked, key=lambda two: $cut_order):
        if sum(c in near[b] for c in near[a]) >= $needs_shared:
            cut(a, b)
    @}
    @needs_shared&end_turns-together{
    # All at once, so nobody knows which of the others go. Each has a ticket, and may only count on links that are not asked
    # or have a later ticket. It goes if its ends share $shared_text over such links. So a way round always stays.
    unsure, gone = set(), []
    for a, b in sorted(asked, key=lambda two: $cut_order):
        shared = [c for c in near[a] if c in near[b] and pair(a, c) not in unsure and pair(b, c) not in unsure]
        if len(shared) >= $needs_shared:
            gone.append((a, b))
        unsure.add((a, b))
    for a, b in gone:
        cut(a, b)
    @}
    @}

def unwanted(a, b, each):
    @minds_cut-either| # Whether one of the two wants to cut their link.
    @minds_cut-either| return each[a, b]["cut"] > 0 or each[b, a]["cut"] > 0
    @minds_cut-both| # Whether both want to cut their link.
    @minds_cut-both| return each[a, b]["cut"] > 0 and each[b, a]["cut"] > 0

def costs($costs_args):
    # Whether somebody must pay for this link.
    @ends-unpaid| return not unwanted(a, b, each)
    @!ends-unpaid&cuts| return near[a][b]["idle"] > $unused_for and not unwanted(a, b, each)
    @!ends-unpaid&!cuts| return near[a][b]["idle"] > $unused_for
