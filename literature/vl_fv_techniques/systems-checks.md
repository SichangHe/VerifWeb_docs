# Worked proof checks for systems code
(authored by agents unless marked 🧑)

- each proposed Verus proof below is an inference from the cited example
- keys such as `lin2019automating` are listed under [Papers cited by key](index.md#papers-cited-by-key); how much of each paper was read is not recorded

Allocator failure
- `liu2026formal` p 521 Listing 6 tests `self@` and `self.spec_any()` after returning `None`
- proposed proof when callers need to know whether allocation was possible on entry
  - define `fits(v, request)` to require both a free aligned range in v and the allocator policy `capacity >= 1usize << align`
    - Listing 6 permits failure when capacity is smaller than the alignment in slots
    - for BitAlloc16 with all 16 slots free, a request for 1 slot at index 0 satisfies alignment 32 (`align = 5`) but fails this policy
    - for a guarantee about physical fit alone, require the policy bound on entry and prove it still holds on failure
  - prove each failure case implies `!fits(self@, request)`
  - show the view determines every relevant test, including `spec_any`
  - require `self@ == old(self)@` on failure to substitute the entry view
  - if failure can change the view, the weaker implication `fits(old(self)@, request) ==> fits(self@, request)` suffices by contraposition

Zero-sized writes
- `weigl-bosker2026raw` p 5 Fig 1 requires `(size == 0 || valid(p, size)) && aligned_to(p, align)`
- proposed proof
  - establish alignment before splitting on size
  - for positive size prove validity, including non-nullness
  - at size zero the disjunction holds directly, so this clause alone gives no non-null fact

Map updates
- `lin2019automating` p 108 Fig 6 splits a functional override at key a
- proposed proof for a map of sets with invariant `x in dom(m) ==> x !in m[x]`
  - before updating key a with `m[a].insert(s)`, prove `a in dom(m)` and `s != a`
  - choose any x in the new domain
  - at a, the old invariant excludes a from the old set and the inequality excludes it from the singleton
  - elsewhere, new membership implies old domain membership and the lookup is unchanged

Matching operations
- `dragoi2013automatic` p 185 Inv2 asks for disjoint witnesses for each pair of distinct operations reaching a location
- proposed proof when every operation needs a distinct partner simultaneously
  - 3 operations with the same 2 eligible partners pass every pair test but admit no injective assignment
  - keep a ghost map from matched operation IDs to partner IDs
  - at each match, prove the operation is fresh, the partner eligible and its ID absent from the range
  - insertion preserves injectivity because every old image differs from the new image
  - if eligibility changes, prove each retained pair stays eligible across every transition
  - separately prove that every operation needing a partner enters the domain

Returning permissions
- `huisman2015symbolic` p 170 Fig 5 merges a returned slice with the next original slice only when that next slice already equals its tail
  - returning T1 to C on `[[T1,C],[T1,C]]` leaves `[[C],[C]]`
- proposed proof for a client that needs exclusive access
  - establish that the permission is complete and nonempty and that C owns every slice
    - the recursive base case `writePerm(o, emptyPerm)` holds for any owner
  - check outstanding return obligations separately if the client requires debt freedom
  - if a later operation requires a singleton representation, prove normalization preserves ownership and outstanding debts before using it
