# /// script
# requires-python = ">=3.13"
# dependencies = [
#     "matplotlib>=3.11.2",
#     "networkx>=3.7",
# ]
# ///

from pathlib import Path

import networkx as nx
import matplotlib.pyplot as plt


def build_graph(filepath: Path):
    G = nx.DiGraph()
    G = nx.Graph()
    for line in filepath.read_text().splitlines():
        elements = line.split(" ")
        if "from" in line:  # relative point
            point, _, offsets, _, target_point = elements
            x, y = list(map(int, offsets.split(",")))
            G.add_nodes_from([point, target_point])
            G.add_edge(point, target_point, x=x, y=y)
        if "between" in line:  # between two points
            point, _, _, first, _, second = elements
            G.add_nodes_from([point, first, second])
            G.add_edges_from([(point, first), (point, second)])
        if "at" in line:
            point, _, _, coordinates = elements
            x, y = list(map(int, coordinates.split(",")))
            G.add_node(point, x=x, y=y)
    return G


def main() -> None:
    G = build_graph(Path("input.txt"))
    (C_x,) = list(filter(lambda G: "X" in G, nx.connected_components(G)))
    G_x = G.subgraph(C_x)
    pos = nx.bfs_layout(G_x, start="X")
    _, ax = plt.subplots(constrained_layout=True)
    ax.set_axis_off()
    nx.draw_networkx_nodes(G_x, pos, ax=ax)
    nx.draw_networkx_labels(G_x, pos, ax=ax)
    nx.draw_networkx_edges(G_x, pos, edge_color="grey", ax=ax)
    plt.show()


if __name__ == "__main__":
    main()
