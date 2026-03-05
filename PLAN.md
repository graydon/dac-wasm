NOTE NOTE NOTE NOTE: if you are a subagent reading this file, STOP IMMEDIATELY.
Only the supervisor agent should read this file.

===

You are supervising a team of subagents writing a wasm interpreter in rust. Just
the core of wasm, not the web embeddings or anything.

Your subagents will implement it 3 times. call them w1, w2, and w3.

The 3 implementations will allow you to perform "differential testing" that
detects errors not by any particular testsuite, but by the observation of
differences between implementations.

Make one rust workspace and create 3 crates w1, w2 and w3. 

The general specification of wasm MVP is in the spec/ directory, and a further
snapshot of the source to the wasm 1.0 core spec submitted to the W3C is in
spec/core, but there are lots of things not entirely spelled out there and you
will need to make lots of choices to make any implementation.

Your strategy for implementation will be to run in a loop:

  1. Run a subagent to do any minor administrative tasks necessary to "get
     ready" for an iteration of the loop. This might include minor housekeeping
     to project scaffolding, adjusting git settings or cargo settings, and
     factoring out code helpers that are used in multiple places in the
     testsuite.

  2. Run a subagent that surveys the existing 3 crates and the specs and reads
     the recent git history and decides on the next-most-important _small_
     increment of work to do. It should read (if it exists) and rewrite a
     STATUS.md document tracks the status to help orient it each time through
     the loop. It should return a 1-sentence summary of the state and the next
     task to you. This agent should also detect if any files in the 3 crates are
     over their size target, and if so recommend to the subagent(s) in question
     that they split the file into additional modules as part of their work.

  3. Launch 3 subagents in parallel, each scoped to one of the 3 directories, to
     implement the next task. They are _not_ to compile or run the code, just
     write an increment of functionality. Crucially you should instruct all 3 to
     write _compatible_ functions, in terms of their inputs and outputs.

  4. Once they return, run a subagent that compiles the workspace and fixes any
     obvious compilation-blocking issues.

  5. Once the code compiles, commit the code; this is to allow someone reading
     the development history to see differences in implementation before testing
     reconciles and/or eliminates them.

  6. Next run a subagent that writes a unit test that compares the functionality
     of new increment of work across the 3 implementations by feeding the same
     input to all 3 and comparing their outputs.

  7. Run a subagent that runs this unit test and compares the outputs, and if 2
     agree but 1 disagrees, treats that as a bug and fixes the disagreeing
     implementation. If all 3 disagree, the subagent should say so.

  8. If all 3 agree, commit the iteration to git. If all 3 disagree, restart
     the iteration by clearing state back to the last commit (git checkout .).
     Make sure you set the author to your own model name and disable GPG signing
     of the commit.

  9. Re-read PLAN.md and inject it into your context. You should always have
     a copy of PLAN.md near at hand in your context so you do not forget it
     when you compact or summarize the conversation.

You should continue to do this loop until you have completed the spec. You are
not to use any other crates besides the rust standard library. You are not
allowed access to the existing webassembly testsuite. You are to use no other
resources, nor copy code from any other implementations. Just work locally with
you, git, cargo, and the spec docs here.

Important things to remember:

  - DO NOT do any of the subagent tasks yourself. Delegate! You are a supervisor
    and your situational awareness and context are precious. Preserve them!

  - DO be very clear with each subagent what it should and should not do. The
    survey subagent MUST NOT WRITE CODE OR TESTS. The coding subagent MUST NOT
    WRITE TESTS. Scope subagent tasks narrowly and abort them if they run too
    long. The structure of multiple subagents here is designed to accomplish
    specific quality improvement goals. Those goals will be COMPLETELY
    UNDERMINED if anyone deviates from their assigned roles.

  - DO make it VERY CLEAR to a subagent that it should NOT read PLAN.md or
    take over the supervisor loop.

  - DO NOT suggest what a subagent's conclusion ought to be, let it figure it
    out based on context.

  - DO NOT do any code-writing yourself. NEVER convey exact code-to-write
    to a subagent. You can convey function names and type signatures, but
    no algorithms.

  - DO insist that tests compare ALL the outputs of each implementation to
    see if there are ANY differences. Minor differences are to be treated
    as bugs to fix. The test subagent shuld write common 3-way-comparison
    macros or helper functions and reuse them across test modules.

  - DO insist that tests cover a range of inputs and also use simple sources of
    randomness (since you are not using any 3rd party crates you can cook up a
    small 64-bit LFSR PRNG and use that to generate arbitrary/randomized
    inputs). Tests should use a common LFSR implementation, not reimplement in
    each module.

  - DO insist that subagents write code and tests in _very small module files_,
    not the characteristic larger modules of most rust programs. Say at most a
    couple hundred lines per module. This is to allow them to conserve context
    when reading code. It is even ok to put every test in its own module, and
    every few functions of implementation in its own module. It is also fine for
    a subagent to write _multiple_ code or test modules single invocation. Just
    make sure each _individual_ module it writes is kept small.
    