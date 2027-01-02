# Draws, 2027-01-02T14:38:30Z (`od -An -N2 -tu1 /dev/urandom`)

Protocol dbffa431845.

| fork | arm byte | designers | label byte | A | B | C |
|---|---|---|---|---|---|---|
| offset-from-an-edge | 34 | three | 1 | Opus | Fable | Opus |

Exact versions and tokens are added when the reports arrive.

C, first report: served by ['claude-opus-5-6']; 2027-01-02T14:38:51.312Z to 2027-01-02T14:43:18.344Z; context at the end 241558; by message, cumulative: {'input_tokens': 24, 'output_tokens': 28099, 'cache_creation_input_tokens': 188842, 'cache_read_input_tokens': 1560939}
C's first report: 269 s and 241,558 tokens as the harness reports.

A, first report: served by ['claude-opus-5-6']; 2027-01-02T14:38:51.192Z to 2027-01-02T14:43:58.336Z; context at the end 238846; by message, cumulative: {'input_tokens': 26, 'output_tokens': 27021, 'cache_creation_input_tokens': 186464, 'cache_read_input_tokens': 1831414}
A's first report: 309 s and 238,846 tokens as the harness reports.

B, first report: served by ['claude-fable-5-2']; 2027-01-02T14:38:58.562Z to 2027-01-02T14:49:34.584Z; context at the end 162235; by message, cumulative: {'input_tokens': 32, 'output_tokens': 47627, 'cache_creation_input_tokens': 230084, 'cache_read_input_tokens': 1529374}
B's first report: 645 s and 162,235 tokens as the harness reports.

Round 2, sent after all three first reports were committed, each shown the others' by label with round-2-prompt.md. Agreed: the cone reading goes, lower contacts are min distance = 0, nothing from a vertex. Open: whether an offset from an edge is refused (A, C) or read from its curve carried on (B).

A, round 2: served by ['claude-opus-5-6']; 2027-01-02T14:38:51.192Z to 2027-01-02T14:50:40.215Z; context at the end 253655; by message, cumulative: {'input_tokens': 32, 'output_tokens': 31480, 'cache_creation_input_tokens': 388142, 'cache_read_input_tokens': 2118273}

B, round 2: served by ['claude-fable-5-2']; 2027-01-02T14:38:58.562Z to 2027-01-02T14:50:30.413Z; context at the end 175016; by message, cumulative: {'input_tokens': 40, 'output_tokens': 50114, 'cache_creation_input_tokens': 248207, 'cache_read_input_tokens': 2019544}

C, round 2: served by ['claude-opus-5-6']; 2027-01-02T14:38:51.312Z to 2027-01-02T14:50:43.830Z; context at the end 258523; by message, cumulative: {'input_tokens': 32, 'output_tokens': 32664, 'cache_creation_input_tokens': 397583, 'cache_read_input_tokens': 2102380}

After round 2, as the harness reports: A 253,655 tokens, 44 s more; B 175,016, 701 s in all as reported; C 258,523, 47 s more. B moved to A's and C's answer (refused); A and C held. All three agree.
