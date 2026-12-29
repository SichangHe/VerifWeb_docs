# Consistency study: quoted sources
(authored by agents unless marked 🧑)

Verbatim excerpts cited as Source 1-21 in [study.md](study.md).

### Source 1

[verdi-raft · EndToEndLinearizability.v L471–483](https://github.com/uwplse/verdi-raft/blob/a3375e867326a82225e724cc1a7b4758b029376f/theories/RaftProofs/EndToEndLinearizability.v#L471-L483)

```
  Theorem raft_linearizable :
    forall failed net tr,
      input_correct tr ->
      step_failure_star (params := failure_params) step_failure_init (failed, net) tr ->
      exists l tr1 st,
        equivalent _ (import tr) l /\
        exported (get_input tr) (get_output tr) l tr1 /\
        step_1_star init st tr1.
  Proof using. 
    intros.
    eapply (@raft_linearizable' orig_base_params one_node_params raft_params); eauto;
    auto with typeclass_instances.
  Qed.
```

### Source 2

[verdi-raft · RaftLinearizableProofs.v L994–998](https://github.com/uwplse/verdi-raft/blob/a3375e867326a82225e724cc1a7b4758b029376f/theories/Raft/RaftLinearizableProofs.v#L994-L998)

```
  Definition input_correct (tr : list (name * (raft_input + list raft_output))) : Prop :=
    (forall client id i i' h h',
       In (h, inl (ClientRequest client id i)) tr ->
       In (h', inl (ClientRequest client id i')) tr ->
       i = i').
```

### Source 3

[verdi-raft · Linearizability.v L249–261](https://github.com/uwplse/verdi-raft/blob/a3375e867326a82225e724cc1a7b4758b029376f/theories/Raft/Linearizability.v#L249-L261)

```
  Fixpoint good_trace (l : list IR) : Prop :=
    match l with
      | [] => True
      | IRI k :: IRO k' :: l' => k = k' /\ good_trace l'
      | IRI k :: IRU k' :: l' => k = k' /\ good_trace l'
      | _ => False
    end.

  Definition equivalent (l : list op) (ir : list IR) : Prop :=
    good_trace ir /\
    exists ir',
      acknowledge_all_ops l ir' /\
      IR_equivalent ir' ir.
```

### Source 4

[verdi-raft · Linearizability.v L114–127](https://github.com/uwplse/verdi-raft/blob/a3375e867326a82225e724cc1a7b4758b029376f/theories/Raft/Linearizability.v#L114-L127)

```
  Definition good_move (x y : IR) : Prop :=
    (forall k k', ~ (x = IRO k /\ y = IRI k')) /\
    (forall k, ~ (x = IRI k /\ y = IRO k)) /\
    (forall k, ~ (x = IRI k /\ y = IRU k)).

  Inductive IR_equivalent : list IR -> list IR -> Prop :=
  | IR_equiv_nil : IR_equivalent [] []
  | IR_equiv_cons : forall x xs ys,
                   IR_equivalent xs ys ->
                   IR_equivalent (x :: xs) (x :: ys)
  | IR_equiv_move : forall x y xs ys,
                   IR_equivalent xs ys ->
                   good_move x y ->
                   IR_equivalent (x :: y :: xs) (y :: x :: ys)
```

### Source 5

[verdi-raft · RaftLinearizableProofs.v L43–54](https://github.com/uwplse/verdi-raft/blob/a3375e867326a82225e724cc1a7b4758b029376f/theories/Raft/RaftLinearizableProofs.v#L43-L54)

```
  Inductive exported (env_i : key -> option input) (env_o : key -> option output) :
    list (IR key) -> list (input * output) -> Prop :=
  | exported_nil : exported env_i env_o nil nil
  | exported_IO : forall k i o l tr,
                    env_i k = Some i ->
                    env_o k = Some o ->
                    exported env_i env_o l tr ->
                    exported env_i env_o (IRI k :: IRO k :: l) ((i, o) :: tr)
  | exported_IU : forall k i o l tr,
                    env_i k = Some i ->
                    exported env_i env_o l tr ->
                    exported env_i env_o (IRI k :: IRU k :: l) ((i, o) :: tr).
```

### Source 6

[tulip · README.md L6–7](https://github.com/mit-pdos/tulip/blob/d6651a700188640344d34785d5ffedd14e252720/README.md#L6-L7)

```
Tulip exposes a strong (i.e., strict serializability) and simple transactional key-value store
interface to users. It supports the following features:
```

### Source 7

[perennial · txn_run.v L10–33](https://github.com/mit-pdos/perennial/blob/18853d96ca96a6512469a8757035b5d183dec601/src/program_proof/tulip/program/txn/txn_run.v#L10-L33)

```
  Definition body_spec
    (body : val) (txn : loc) tid r
    (P : dbmap -> Prop) (Q : dbmap -> dbmap -> Prop)
    (Rc : dbmap -> dbmap -> iProp Σ) (Ra : dbmap -> iProp Σ)
    γ τ : iProp Σ :=
    ∀ Φ,
    own_txn txn tid r γ τ ∗ ⌜P r⌝ ∗ txnmap_ptstos τ r -∗
    (∀ ok : bool,
       (own_txn txn tid r γ τ ∗
        if ok
        then ∃ w, ⌜Q r w ∧ dom r = dom w⌝ ∗ (Rc r w ∧ Ra r) ∗ txnmap_ptstos τ w
        else Ra r) -∗ Φ #ok) -∗
    WP body #txn {{ v, Φ v }}.

  Theorem wp_Txn__Run
    txn (body : val)
    (P : dbmap -> Prop) (Q : dbmap -> dbmap -> Prop)
    (Rc : dbmap -> dbmap -> iProp Σ) (Ra : dbmap -> iProp Σ) γ :
    (∀ r w, (Decision (Q r w))) ->
    ⊢ {{{ own_txn_uninit txn γ ∗ (∀ tid r τ, body_spec body txn tid r P Q Rc Ra γ τ) }}}
      <<< ∀∀ (r : dbmap), ⌜P r ∧ dom r ⊆ keys_all⌝ ∗ own_db_ptstos γ r >>>
        Txn__Run #txn body @ ↑sysNS
      <<< ∃∃ (ok : bool) (w : dbmap), if ok then ⌜Q r w⌝ ∗ own_db_ptstos γ w else own_db_ptstos γ r >>>
      {{{ RET #ok; own_txn_uninit txn γ ∗ if ok then Rc r w else Ra r }}}.
```

### Source 8

[perennial · print_assumptions.v L3–8](https://github.com/mit-pdos/perennial/blob/18853d96ca96a6512469a8757035b5d183dec601/src/program_proof/tulip/print_assumptions.v#L3-L8)

```
(* Interface of tulip *)
Definition tulip_theorems := (
	@wp_mkTxn, @wp_Txn__Run, @wp_Txn__Read, @wp_Txn__Write, @wp_Txn__Delete,
	@wp_start
).
Print Assumptions tulip_theorems.
```

### Source 9

[perennial · trusted_time.v L6–7](https://github.com/mit-pdos/perennial/blob/18853d96ca96a6512469a8757035b5d183dec601/src/goose_lang/trusted/github_com/mit_pdos/tulip/trusted_time.v#L6-L7)

```
Definition GetTime : val :=
  λ: <>, grove_ffi.GetTSC #().
```

### Source 10

[crdt-isabelle · Counter.thy L38–44](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/Counter.thy#L38-L44)

```
corollary (in counter) counter_convergence:
  assumes "set (node_deliver_messages xs) = set (node_deliver_messages ys)"
      and "xs prefix of i"
      and "ys prefix of j"
    shows "apply_operations xs = apply_operations ys"
  using assms by(auto simp add: apply_operations_def intro: hb.convergence_ext
      concurrent_operations_commute node_deliver_messages_distinct hb_consistent_prefix)
```

### Source 11

[crdt-isabelle · ORSet.thy L229–234](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/ORSet.thy#L229-L234)

```
theorem (in orset) convergence:
  assumes "set (node_deliver_messages xs) = set (node_deliver_messages ys)"
      and "xs prefix of i" and "ys prefix of j"
    shows "apply_operations xs = apply_operations ys"
using assms by(auto simp add: apply_operations_def intro: hb.convergence_ext concurrent_operations_commute
                node_deliver_messages_distinct hb_consistent_prefix)
```

### Source 12

[crdt-isabelle · Convergence.thy L353–372](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/Convergence.thy#L353-L372)

```
locale strong_eventual_consistency = happens_before +
  fixes op_history :: "'a list \<Rightarrow> bool"
    and initial_state :: "'b"
  assumes causality:     "op_history xs \<Longrightarrow> hb_consistent xs"
  assumes distinctness:  "op_history xs \<Longrightarrow> distinct xs"
  assumes commutativity: "op_history xs \<Longrightarrow> concurrent_ops_commute xs"
  assumes no_failure:    "op_history(xs@[x]) \<Longrightarrow> apply_operations xs initial_state = Some state \<Longrightarrow> \<langle>x\<rangle> state \<noteq> None"
  assumes trunc_history: "op_history(xs@[x]) \<Longrightarrow> op_history xs"
begin

theorem sec_convergence:
  assumes "set xs = set ys"
          "op_history xs"
          "op_history ys"
  shows   "apply_operations xs = apply_operations ys"
  by (meson assms convergence causality commutativity distinctness)

theorem sec_progress:
  assumes "op_history xs"
  shows   "apply_operations xs initial_state \<noteq> None"
```

### Source 13

[crdt-isabelle · Counter.thy L48–54](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/Counter.thy#L48-L54)

```
sublocale sec: strong_eventual_consistency weak_hb hb interp_msg
  "\<lambda>ops. \<exists>xs i. xs prefix of i \<and> node_deliver_messages xs = ops" 0
  apply(standard; clarsimp simp add: hb_consistent_prefix drop_last_message
      node_deliver_messages_distinct concurrent_operations_commute)
   apply(metis (full_types) interp_msg_def counter_op.elims)
  using drop_last_message apply blast
  done
```

### Source 14

[crdt-isabelle · ORSet.thy L238–245](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/ORSet.thy#L238-L245)

```
sublocale sec: strong_eventual_consistency weak_hb hb interp_msg
  "\<lambda>ops.\<exists>xs i. xs prefix of i \<and> node_deliver_messages xs = ops" "\<lambda>x.{}"
  apply(standard; clarsimp simp add: hb_consistent_prefix node_deliver_messages_distinct
        concurrent_operations_commute)
   apply(metis (no_types, lifting) apply_operations_def bind.bind_lunit not_None_eq
     hb.apply_operations_Snoc kleisli_def apply_operations_never_fails interp_msg_def)
  using drop_last_message apply blast
done
```

### Source 15

[crdt-isabelle · Network.thy L30–32](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/Network.thy#L30-L32)

```
locale node_histories = 
  fixes history :: "nat \<Rightarrow> 'evt list"
  assumes histories_distinct [intro!, simp]: "distinct (history i)"
```

### Source 16

[crdt-isabelle · Network.thy L176–185](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/Network.thy#L176-L185)

```
locale network = node_histories history for history :: "nat \<Rightarrow> 'msg event list" +
  fixes msg_id :: "'msg \<Rightarrow> 'msgid"
  (* Broadcast/Deliver interaction *)
  assumes delivery_has_a_cause: "\<lbrakk> Deliver m \<in> set (history i) \<rbrakk> \<Longrightarrow>
                                    \<exists>j. Broadcast m \<in> set (history j)"
      and deliver_locally: "\<lbrakk> Broadcast m \<in> set (history i) \<rbrakk> \<Longrightarrow>
                                    Broadcast m \<sqsubset>\<^sup>i Deliver m"
      and msg_id_unique: "\<lbrakk> Broadcast m1 \<in> set (history i);
                            Broadcast m2 \<in> set (history j);
                            msg_id m1 = msg_id m2 \<rbrakk> \<Longrightarrow> i = j \<and> m1 = m2"
```

### Source 17

[crdt-isabelle · Network.thy L230–231](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/Network.thy#L230-L231)

```
locale causal_network = network +
  assumes causal_delivery: "Deliver m2 \<in> set (history j) \<Longrightarrow> hb m1 m2 \<Longrightarrow> Deliver m1 \<sqsubset>\<^sup>j Deliver m2"
```

### Source 18

[crdt-isabelle · Network.thy L446–449](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/Network.thy#L446-L449)

```
locale network_with_ops = causal_network history fst
  for history :: "nat \<Rightarrow> ('msgid \<times> 'op) event list" +
  fixes interp :: "'op \<Rightarrow> 'state \<rightharpoonup> 'state"
  and initial_state :: "'state"
```

### Source 19

[crdt-isabelle · Network.thy L548–551](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/Network.thy#L548-L551)

```
locale network_with_constrained_ops = network_with_ops +
  fixes valid_msg :: "'c \<Rightarrow> ('a \<times> 'b) \<Rightarrow> bool"
  assumes broadcast_only_valid_msgs: "pre @ [Broadcast m] prefix of i \<Longrightarrow>
             \<exists>state. apply_operations pre = Some state \<and> valid_msg state m"
```

### Source 20

[crdt-isabelle · Counter.thy L18–24](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/Counter.thy#L18-L24)

```
datatype operation = Increment | Decrement

fun counter_op :: "operation \<Rightarrow> int \<rightharpoonup> int" where
  "counter_op Increment x = Some (x + 1)" |
  "counter_op Decrement x = Some (x - 1)"

locale counter = network_with_ops _ counter_op 0
```

### Source 21

[crdt-isabelle · ORSet.thy L31–37](https://github.com/trvedata/crdt-isabelle/blob/0b049554d764f7c08ae1012b3c71195b00979218/src/ORSet.thy#L31-L37)

```
definition valid_behaviours :: "('id, 'a) state \<Rightarrow> 'id \<times> ('id, 'a) operation \<Rightarrow> bool" where
  "valid_behaviours state msg \<equiv>
     case msg of
       (i, Add j  e) \<Rightarrow> i = j |
       (i, Rem is e) \<Rightarrow> is = state e"

locale orset = network_with_constrained_ops _ interpret_op "\<lambda>x. {}" valid_behaviours
```
