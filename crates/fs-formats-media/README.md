# fs-formats-media

Layer 1 (a module crate). The object host's `MediaFinder` port implemented over `fs-formats-finding`: the declarations of the installed,
verified format packages decide, exactly one media type proven by the bytes is the answer, a name or a claim is never passed in, and what
cannot be proven is no answer (the host then stores `application/octet-stream`). The declarations come from the composition root; this crate
holds no list. The host keeps only the trait.
