from pathlib import Path
from collections import deque
from heapq import heappush, heappop
from time import perf_counter
import re
import sys


MAX_NODES = 500_000


def parse(path):
    source = path.read_text().strip()

    rooms = {}

    for match in re.finditer(
        r'Room "(.)":\s*(.*?)(?=Room "|$)',
        source,
        re.S
    ):
        name, content = match.groups()

        rows = [
            line.strip()
            for line in content.splitlines()
            if line.strip()
        ]

        recursive = [
            row for row in rows
            if not set(row) <= {"#", "."}
        ]

        mundane = [
            row for row in rows
            if set(row) <= {"#", "."}
        ]

        rooms[name] = (recursive, mundane)

    assert "T" in rooms

    return rooms


def add_edge(graph, a, b, weight):
    if a == b:
        return

    graph.setdefault(a, {})
    graph.setdefault(b, {})

    previous = graph[a].get(b)

    if previous is None or weight < previous:
        graph[a][b] = weight
        graph[b][a] = weight


def remove_node(graph, node):
    for other in list(graph[node]):
        del graph[other][node]

    del graph[node]


def compress(graph, ports):
    terminals = set(ports.values())

    # Suppression iterative des impasses internes.
    queue = deque(
        node
        for node, neighbors in graph.items()
        if node not in terminals and len(neighbors) <= 1
    )

    while queue:
        node = queue.popleft()

        if node not in graph:
            continue

        if node in terminals or len(graph[node]) > 1:
            continue

        neighbors = list(graph[node])

        remove_node(graph, node)

        for other in neighbors:
            if other not in terminals and len(graph[other]) <= 1:
                queue.append(other)

    # Suppression des composantes possedant
    # moins de deux portes exterieures.
    visited = set()

    for start in list(graph):
        if start in visited or start not in graph:
            continue

        component = []
        stack = [start]
        visited.add(start)

        terminal_count = 0

        while stack:
            node = stack.pop()

            component.append(node)

            if node in terminals:
                terminal_count += 1

            for other in graph[node]:
                if other not in visited:
                    visited.add(other)
                    stack.append(other)

        if terminal_count < 2:
            for node in component:
                remove_node(graph, node)

    ports = {
        position: node
        for position, node in ports.items()
        if node in graph
    }

    terminals = set(ports.values())

    # Compression des chaines internes.
    queue = deque(
        node
        for node, neighbors in graph.items()
        if node not in terminals and len(neighbors) == 2
    )

    while queue:
        node = queue.popleft()

        if node not in graph:
            continue

        if node in terminals or len(graph[node]) != 2:
            continue

        (a, wa), (b, wb) = list(graph[node].items())

        remove_node(graph, node)

        add_edge(graph, a, b, wa + wb)

        for other in (a, b):
            if other not in terminals and len(graph[other]) == 2:
                queue.append(other)

    return graph, ports


def mundane_graph(grid):
    n = len(grid)

    graph = {}
    ports = {}

    for y, row in enumerate(grid):
        for x, value in enumerate(row):
            if value != ".":
                continue

            node = (x, y)

            graph.setdefault(node, {})

            if x == 0:
                ports[("W", y)] = node

            if x == n - 1:
                ports[("E", y)] = node

            if y == 0:
                ports[("N", x)] = node

            if y == n - 1:
                ports[("S", x)] = node

            for dx, dy in [(1, 0), (0, 1)]:
                nx = x + dx
                ny = y + dy

                if (
                    0 <= nx < n
                    and 0 <= ny < n
                    and grid[ny][nx] == "."
                ):
                    add_edge(
                        graph,
                        node,
                        (nx, ny),
                        1,
                    )

    return compress(graph, ports)


def compose(template, previous, child_width):
    n = len(template)

    graph = {}
    ports = {}
    child_ports = {}

    estimated_nodes = sum(
        len(previous[name][0])
        for row in template
        for name in row
    )

    if estimated_nodes > MAX_NODES:
        raise MemoryError(
            f"Limite preventive : {estimated_nodes:,} sommets"
        )

    # Instanciation des graphes compresses.
    for y, row in enumerate(template):
        for x, name in enumerate(row):
            subgraph, subports = previous[name]

            mapping = {}

            for node in subgraph:
                identifier = len(graph)

                mapping[node] = identifier
                graph[identifier] = {}

            for node, neighbors in subgraph.items():
                a = mapping[node]

                for other, weight in neighbors.items():
                    b = mapping[other]

                    if a < b:
                        add_edge(graph, a, b, weight)

            local = {
                position: mapping[node]
                for position, node in subports.items()
            }

            child_ports[(x, y)] = local

            # Conservation des portes exterieures.
            for (side, offset), node in local.items():
                if side == "W" and x == 0:
                    ports[(side, y * child_width + offset)] = node

                elif side == "E" and x == n - 1:
                    ports[(side, y * child_width + offset)] = node

                elif side == "N" and y == 0:
                    ports[(side, x * child_width + offset)] = node

                elif side == "S" and y == n - 1:
                    ports[(side, x * child_width + offset)] = node

    # Connexions entre salles adjacentes.
    for y in range(n):
        for x in range(n):
            local = child_ports[(x, y)]

            if x + 1 < n:
                right = child_ports[(x + 1, y)]

                for (side, offset), node in local.items():
                    if side != "E":
                        continue

                    other = right.get(("W", offset))

                    if other is not None:
                        add_edge(graph, node, other, 1)

            if y + 1 < n:
                bottom = child_ports[(x, y + 1)]

                for (side, offset), node in local.items():
                    if side != "S":
                        continue

                    other = bottom.get(("N", offset))

                    if other is not None:
                        add_edge(graph, node, other, 1)

    return compress(graph, ports)


def shortest_crossing(graph, ports):
    starts = {
        node
        for (side, _), node in ports.items()
        if side == "W"
    }

    targets = {
        node
        for (side, _), node in ports.items()
        if side == "E"
    }

    distances = {}
    queue = []

    for node in starts:
        distances[node] = 0
        heappush(queue, (0, node))

    while queue:
        distance, node = heappop(queue)

        if distance != distances[node]:
            continue

        if node in targets:
            return distance

        for other, weight in graph[node].items():
            candidate = distance + weight

            if candidate < distances.get(other, float("inf")):
                distances[other] = candidate
                heappush(queue, (candidate, other))

    return None


def solve(path, expansions=8):
    started = perf_counter()

    rooms = parse(path)

    n = len(rooms["T"][0])

    previous = {
        name: mundane_graph(grid)
        for name, (_, grid) in rooms.items()
    }

    width = n

    print(f"\n=== {path} ===", flush=True)

    print(
        f"Niveau ordinaire | largeur={width:,} | "
        f"sommets={sum(len(g) for g, _ in previous.values()):,} | "
        f"portes={sum(len(p) for _, p in previous.values()):,}",
        flush=True,
    )

    # Le premier assemblage correspond a zero
    # expansion recursive supplementaire.
    for depth in range(expansions + 1):
        level_start = perf_counter()

        current = {}

        for name, (template, _) in rooms.items():
            current[name] = compose(
                template,
                previous,
                width,
            )

        width *= n
        previous = current

        graph, ports = current["T"]

        answer = shortest_crossing(graph, ports)

        total_nodes = sum(
            len(g)
            for g, _ in current.values()
        )

        total_ports = sum(
            len(p)
            for _, p in current.values()
        )

        maximum = max(
            len(g)
            for g, _ in current.values()
        )

        elapsed = perf_counter() - level_start

        print(
            f"Expansion {depth} | "
            f"largeur={width:,} | "
            f"sommets={total_nodes:,} | "
            f"max/salle={maximum:,} | "
            f"portes={total_ports:,} | "
            f"T={len(graph):,} | "
            f"distance={answer} | "
            f"temps={elapsed:.3f}s",
            flush=True,
        )

        if path.name == "example.txt" and depth == 0:
            assert answer == 40, answer

    print(
        f"Temps total : {perf_counter() - started:.6f}s",
        flush=True,
    )

    print(f"RESULTAT FINAL : {answer}", flush=True)

    return answer


if __name__ == "__main__":
    example = Path("days/day12/example.txt")
    personal = Path("days/day12/input.txt")

    if len(sys.argv) > 1:
        MAX_NODES = int(sys.argv[1])

    print(
        f"Limite preventive : {MAX_NODES:,} sommets",
        flush=True,
    )

    result = solve(example)

    assert result == 19_472_200, (
        f"Exemple incorrect : {result}"
    )

    print("\nOK - EXEMPLE OFFICIEL VALIDE.", flush=True)

    result = solve(personal)

    print("\n=== REPONSE PERSONNELLE P1 ===")
    print(result)
