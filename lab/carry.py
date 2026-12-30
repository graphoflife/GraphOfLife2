"""Says an old world in the language of the new engine, by rule. What has no counterpart is listed, never hidden.

    python3.12 lab/carry.py            every world of lab/targets.py: how many can be said, and what gets lost
    python3.12 lab/carry.py NUMBER     one world, in words, as a number, and what gets lost

The old engine (GOL2, a copy: engine/target/lab/gol2-one) tells the settings of a world, the new one (LIFE) reads the words.
"""
import collections, json, os, subprocess, sys

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OLD = os.environ.get("GOL2", f"{HERE}/engine/target/lab/gol2-one")
NEW = os.environ.get("LIFE", f"{HERE}/engine/target/release/life")
SMALL = ["fixed", "compares", "remembers", "listens", "net", "net", "net", "rules"]
# Old settings that say nothing by themselves, or that `carry` asks for below. Any other unusual one is reported as lost.
KNOWN = set("""contested game_of_moves catch_minds incumbency keep_home winner lost passes births least_child allow_gifting allow_handover parent_keeps birth_links two_parents mate_pays
child_links deaths die_by_chance buy_life cull redistribution strangers_meet crumbs trial mend_on_death tokens_created_per_phase max_age source links link_cut upkeep_to link_consent prune_needs prune_after
link_steering link_search link_upkeep valence inactive_window link_cost minds hidden_layers mutate_on_replication mutation_noise_std exchange_messages sense_last_game sense_time sense_gifts brain_kind
living_minds random_decisions mutation_probability rival mistakes message_amount random_input_amount hidden_activation round founders ring_links ring_moved sink total_tokens seed allocation pool springs wear veins revolt_tokens wealth_guard""".split())


# A fresh small mind said yes to a stranger one time in two. Now it is three times in four, so it is asked less often.
RARE = {k: dict(seek_rate=0.67) for k in ("2", "3", "4")}

def told(number):
    out = subprocess.run([OLD, "settings", number], capture_output=True, text=True, check=True).stdout
    return {k: (v[0], v[1], v[2]) for k, v in json.loads(out)["is"].items()}


def counts(o, contest):
    """The share of the 48 answers of an old small mind that a world ever asked. Mistakes in the others changed nothing, and the new minds have only answers that are asked."""
    towards = {"0": 1, "1": 3, "2": 12}.get(o["minds"], 36) if contest else 0
    itself = (o["contested"] in ("links", "places")) + (o["births"] == "choice") + (o["passes"] in ("signals", "both")) + (contest and o["winner"] == "coalition")
    return (towards + 3 * itself) / 48


def carry(number):
    """Words for the new engine, and what they leave out."""
    all_ = told(number)
    lost = [f"{k}={v}" for k, (v, means, unusual) in all_.items() if means and unusual and k not in KNOWN]
    o = {k: v for k, (v, _, _) in all_.items()}
    on = lambda k: o[k] == "on"
    chance = lambda k: 0 if o[k] in ("0", "63") else 2.0 ** -int(o[k])
    w, brain, two = {}, o["minds"] == "brain", o["round"] != "contest_first"
    large = o["births"] == "shares"
    contest = o["contested"] not in ("nothing", "food") and o["round"] != "births_only"

    # The contest.
    if contest:
        w["contest"] = {"moves": "moves", "links": "links", "places": "places", "shares": "places"}[o["contested"]]
        w["game"] = o["game_of_moves"]
        # The old small rules staked evenly on those the mind liked most.
        w["split"] = {"full": "either" if o["contested"] == "shares" and brain else "best", "weakest_first": "poorest_first", "strongest_first": "richest_first"}[o["allocation"]]
        w["home_weight"], w["keep_home"] = o["incumbency"], o["keep_home"]
        w["winner"] = "lottery" if o["winner"] == "lottery" else "larger"
        if o["winner"] == "coalition": w["union"] = "heads" if o["wealth_guard"] == "heads" else "tokens"
        if o["pool"] != "off": w["side"] = "same_mind" if o["pool"] == "genotype" else "relatives"
        w["lost_to"] = "winner" if o["contested"] == "shares" else o["lost"]
        # On links the loser paid one token to the winner where the stakes went back.
        if o["contested"] == "moves" and o["lost"] == "back": w["lost_to"] = "winner"
        if o["contested"] == "links" and o["lost"] == "back": w["lost_to"] = "winner"; lost.append("lost=back: the loser paid one token, now it loses its stake")
        w["moves_in"] = chance("catch_minds") if o["contested"] in ("moves", "links") else 1
        if o["wealth_guard"] == "limit": lost.append("wealth_guard=limit")
        if o["revolt_tokens"] == "separate" and o["winner"] == "coalition": lost.append("revolt_tokens=separate")
        if o["lost"] == "ground" and o["contested"] != "shares": w["bite"] = "one"

    # Tokens that run.
    flow = o["passes"] in ("tokens", "both") or contest and o["wealth_guard"] == "level"
    if flow: w["flow"], w["flow_of"] = "poorest", "tokens"
    # One token went over every link, from the richer to the poorer end.
    if contest and o["wealth_guard"] == "level": w.update(flow="poorer", flow_amount="level")
    if o["contested"] == "food":
        flow = True
        w.update(flow="poorest", flow_of="ground", tax="wear", wear=o["wear"], tax_to="springs" if int(o["springs"]) else "ground", springs=max(1, int(o["springs"])), veins="yes" if on("veins") else "no")

    # Births.
    # The old large births asked only how much. Any amount meant a child.
    # A small mind said nothing, the least or half.
    if large and brain: w.update(births="can", dowry="any")
    elif large or o["births"] == "choice": w.update(births="mind", dowry="either")
    else: w.update(births={"enough": "enough", "win": "won"}[o["births"]], dowry="gain" if o["births"] == "win" else "half")
    # The small rule let one after another have its child, in an order by chance.
    if not large: w.update(birth_turns="chance", search_turns="chance", end_turns="chance")
    w["least_child"] = o["least_child"]
    w["parent_keeps"] = "yes" if on("parent_keeps") or not large else "no"
    if o["two_parents"] != "no": w["second_parent"] = o["two_parents"]
    if on("mate_pays"): w["mate_pays"] = "yes"
    if large:
        w.update(offered="mind", by_chance_too=o["birth_links"], given="mind" if on("allow_handover") else "copied")
    else:
        w.update({"parent": dict(offered="nobody"), "handed_over": dict(offered="half", given="handed"), "one_more": dict(offered="nobody", by_chance_too=1), "many": dict(offered="everybody"), "chosen": dict(offered="mind")}[o["child_links"]])
    if on("allow_gifting"): w["gifts"] = "mind"

    # Deaths.
    kind, trial = o["deaths"], int(o["trial"])
    w["gap"] = {"join_hands": "chain", "one_heir": "heir", "no_passage": "heir", "largest_piece": "open", "estate": "hands" if on("mend_on_death") else "open"}[kind]
    if kind == "no_passage": w["hangers"] = "passages"
    if trial == 4: w["hangers"] = "leaves"
    apart = kind == "estate" and o["cull"] == "off" or kind == "largest_piece" and trial in (9, 10)
    if kind in ("largest_piece", "estate"): w["pieces"] = "live" if apart else "largest"
    if int(o["crumbs"]): w.update(pieces="small", small=o["crumbs"])
    if kind == "estate":
        w["dead_to"] = {"uniform": "anybody", "by_tokens": "by_wealth", "local": "neighbours"}.get(o["redistribution"], o["redistribution"])
        w["oldest"], w["buys_life"] = o["max_age"], "yes" if on("buy_life") else "no"
    else:
        w["dead_to"], w["by_chance"] = "anybody" if kind == "largest_piece" else "neighbours", chance("die_by_chance")
    if trial in (1, 2, 3, 5, 6, 12): lost.append(f"trial={trial}")
    if trial == 8: lost.append("trial=8: the mind says how many links, chance says which")

    # Links.
    ends, search, links = False, [], o["links"]
    if links == "lapse":
        paid, cuts = o["link_upkeep"], o["link_cut"]
        after = o["prune_after"]
        if after != "never" or cuts != "off":
            ends = True
            w["ends"] = "never" if after == "never" else {"off": "unused", "paid_or_used": "unused_and_unpaid", "paid_only": "unpaid"}[paid]
            w.update(needs_shared=o["prune_needs"], minds_cut={"off": "no"}.get(cuts, cuts), unused_for=2 if o["inactive_window"] == "iteration" and two else 1)
            w["upkeep_to"] = "other_end" if o["upkeep_to"] == "end" else "anybody"
        if o["link_search"] != "off":
            free = o["link_search"] in ("walk", "roam", "explore_free") and o["link_search"] != "walk"
            search.append(dict(seekers="mind", finds="steer" if o["link_steering"] == "looking" else "look", way=0, fare="limit" if o["link_search"].endswith("free") else "paid", consent="both" if o["link_consent"] == "mutual" else "seeker"))
            if not free and o["link_search"] not in ("explore", "explore_free"): lost.append(f"link_search={o['link_search']}")
    else:
        if "cut" in links:
            ends = True
            # Where only the largest piece lived on, cuts could break the network. Elsewhere the two ends had to share a neighbour.
            w.update(ends="unused", needs_shared=0 if kind in ("largest_piece", "estate") else 1)
        if "step_on" in links: search.append(dict(seekers="losers" if contest else "everybody", finds="walk", way=2, consent="nobody", instead="yes"))
        if "buy" in links: search.append(dict(seekers="everybody", finds="walk", way=2, consent="seeker", **RARE.get(o["minds"], {})))
        if len(search) == 2: lost.append("losers step on too: a world has one kind of search")
        # Bought links hold a network together, so they are kept.
        search = search[-1:]
    if trial == 10 or int(o["strangers_meet"]):
        if search: lost.append("strangers_meet beside another search")
        else: search.append(dict(seekers="everybody" if int(o["strangers_meet"]) else "lonely", finds="anybody", consent="nobody", seek_rate=1 / int(o["strangers_meet"]) if int(o["strangers_meet"]) else 1))
    for s in search: w.update(s)
    w["most_links"] = o["valence"]
    if o["link_cost"] == "room": w["room"] = "tokens"
    # The old engine never tore the network here, unless only the largest piece lived on.
    if o["link_cost"] in ("room", "locked") and kind != "largest_piece": w["crowded"] = "keep" if kind == "estate" else "hand"
    if o["link_cost"] == "locked": w.update(room="bound" if contest and o["contested"] in ("links", "places") else "tokens")
    if o["link_cost"] == "held": w.update(price=1, price_to="held", birth_payer="child")
    if "buy" in links: w.update(price=1, price_to="other_end")

    # Minds.
    w["minds"] = "brain" if brain else SMALL[int(o["minds"])]
    if o["rival"] != "none": w["rival"] = SMALL[int(o["rival"])]
    share = counts(o, contest) if o["minds"] in ("0", "1", "2", "3") else 1
    w["mistakes"] = o["mutation_probability"] if brain else chance("mistakes") * share
    living = chance("living_minds") * share
    # Living brains changed after every contest unless only copies did.
    if brain and not on("mutate_on_replication"): living = max(living, float(o["mutation_probability"]))
    if living: w["living"] = living
    if brain:
        seen = any(on(k) for k in ("sense_last_game", "sense_time", "sense_gifts"))
        w.update(layers=o["hidden_layers"].replace("-", "."), digits="signs" if o["brain_kind"] == "binary" else "real", passes="both" if o.get("hidden_activation") == "tanh" and o["brain_kind"] != "binary" else "positive", message=o["message_amount"] if on("exchange_messages") else 0, memory="yes" if seen else "no", noise=o["mutation_noise_std"], chance_inputs=o["random_input_amount"])
    elif o["minds"] == "5" or o["rival"] == "5": w["layers"] = "16"
    if on("random_decisions"): w["at_random"] = "yes"

    # New tokens, and tokens that leave.
    income = o["contested"] == "food" or int(o["tokens_created_per_phase"]) > 0 or o["sink"] == "agents"
    if o["sink"] == "agents": w["tax"], w["tax_to"] = "each", "reserve"
    if int(o["tokens_created_per_phase"]):
        phases = 2 if o["round"] == "births_first" else 1
        w["new_tokens"] = phases * int(o["tokens_created_per_phase"])
        w["income_to"] = "springs" if o["source"] == "node" else {"uniform": "anybody", "by_tokens": "by_wealth", "children": "parents", "local": "anybody"}.get(o["redistribution"], o["redistribution"])
        w["springs"] = 1

    # The start, and the order of a step.
    w.update(founders=o["founders"], ring=o["ring_links"], moved=int(o["ring_moved"]) / 100, tokens=o["total_tokens"], seed=o["seed"])
    middle = ("f" if flow else "") + ("m" if living else "") + ("g" if on("allow_gifting") else "") + ("n" if search else "")
    after = o["prune_after"] if links == "lapse" else "contest"
    if o["round"] == "births_only": order = "b" + middle + ("u" if ends else "") + "d"
    elif two: order = "b" + ("u" if ends and after in ("births", "both") else "") + "dc" + middle + ("u" if ends and after in ("contest", "both", "never") else "") + "d"
    else: order = ("c" if contest else "") + middle.replace("n", "") + "b" + ("n" if search else "") + ("u" if ends else "") + "d"
    # New tokens came with those of the dead, at the end. Food rose first.
    w["order"] = order if not income else "i" + order if o["contested"] == "food" else order[:-1] + "i" + order[-1]
    first = ["order"]
    return ";" + ",".join(f"{k}={w[k]}" for k in first + [k for k in w if k not in first]), lost


def number(old):
    words, lost = carry(old)
    out = subprocess.run([NEW, "name", words], capture_output=True, text=True)
    return (out.stdout.strip() or None), words, lost + ([out.stderr.strip()] if out.returncode else [])


if __name__ == "__main__":
    if len(sys.argv) > 1:
        new, words, lost = number(sys.argv[1])
        print(words, new, *lost, sep="\n")
    else:
        import targets
        gone, made = collections.Counter(), 0
        for kind, x, _ in targets.worlds():
            new, _, lost = number(x)
            made += new is not None
            gone.update(lost)
            print(f"{kind:8}{x}\n     -> {new}   {'; '.join(lost)}")
        print(made, "of", len(targets.worlds()), "worlds can be said. Lost:")
        for what, n in gone.most_common(): print(f"{n:4} {what}")
