# The settings of the Local AI Engine: models that run on the person’s own computer. Most of it is for experts, so keep the words that they use.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# How models run on the Neural Engine.
ane_direct = Apple Neural Engine

# Whether the Neural Engine of a Mac computes several short texts in one go. It’s faster on some Macs, and the results are the same.
ane_direct--tight_packing = Several short texts at once

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
ane_direct--tight_packing---older = Tight packing

# How much room downloaded models may take on the drive before files that no model needs are removed.
cache_max_bytes = Space for downloaded models (bytes)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
cache_max_bytes---older = Model cache size

# Disclose engine-bound observations for the release certification runner only. Not in the pages of settings; only a card shows it.
certify_observation = Certification observations

# Where models are downloaded from. Change it only to use a mirror of Hugging Face.
hf_endpoint = Model download address

# Limits for requests that are answered at once. Larger ones become background jobs.
inline = Direct requests

# How much RAM the texts of all requests may take that are being answered. A new request that doesn’t fit in is refused.
inline--byte_budget = RAM for requests in progress (bytes)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
inline--byte_budget---older = In-flight byte budget

# How long a request may take if the program that asks says nothing about it.
inline--deadline_ms = Time limit for a request (milliseconds)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
inline--deadline_ms---older = Request deadline (ms)

# How long a request usually takes. With this number the engine sees whether a new one can still be done in time.
inline--estimated_execution_ms = Expected run time (milliseconds)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
inline--estimated_execution_ms---older = Estimated run time (ms)

# How many models may compute direct requests at the same time. Fewer need less memory of the graphics card.
inline--max_concurrent_workers = Models running at the same time

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
inline--max_concurrent_workers---older = Concurrent workers

# Maximum items in one inline request.
inline--max_items = Items per request

# A request that would probably have to wait longer than this for its turn is refused at once.
inline--max_queue_ms = Longest expected wait (milliseconds)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
inline--max_queue_ms---older = Queue wait limit (ms)

# The most tokens in all texts of one request that is answered at once.
inline--max_tokens = Tokens per request

# Limits for large requests, and how long their results are kept.
jobs = Background jobs

# A large job is done in steps, and a search that waits goes first after each one. This is how many tokens a step has.
jobs--bulk_quantum_tokens = Tokens per step of a job

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
jobs--bulk_quantum_tokens---older = Bulk scheduling quantum

# A job that runs longer ends, and the rest of its results is missing.
jobs--execution_ttl_ms = Time limit for a job (milliseconds)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
jobs--execution_ttl_ms---older = Run time limit (ms)

# A job hands over its results in pieces of about this size. Such a piece is called a page.
jobs--result_page_bytes = Size of a page of results (bytes)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
jobs--result_page_bytes---older = Result page size

# How long the results of a finished job can still be read.
jobs--result_retention_ttl_ms = Keep results for (milliseconds)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
jobs--result_retention_ttl_ms---older = Result retention (ms)

# What the engine writes into its log.
log = Logging

# How often a line in the log says how fast the engine was. 0 turns it off.
log--perf_interval_secs = Time between performance summaries (seconds)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
log--perf_interval_secs---older = Performance summary interval (s)

# How many lines each of the engine’s own programs may write into the log in a second.
log--worker_forward_lines_per_sec = Log lines per second from a process

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
log--worker_forward_lines_per_sec---older = Worker log lines per second

# How long a text may be at most that a model writes on this computer.
microllm_max_tokens = Longest generated text (tokens)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
microllm_max_tokens---older = Generation token limit

# Heading for the models that are ready as soon as this part starts.
preload_models = Startup models

# A checksum by which this part sees that the file of the model is the right one.
preload_models--item--artifact_digest = Artifact digest

# Attention unit count for the model.
preload_models--item--attention_units = Attention units

# The library with which the model is computed.
preload_models--item--backend = Backend

# How exact the numbers of the model are, such as 16 bits.
preload_models--item--dtype = Data type

# The program that computes the model.
preload_models--item--engine = Engine

# How the model is computed, such as on the graphics card.
preload_models--item--execution = Execution mode

# Which kind of model it is, by how it’s built.
preload_models--item--family = Architecture family

# The format of the model’s file.
preload_models--item--format = Format

# The version of the small programs that compute the model on the graphics card.
preload_models--item--kernel_revision = Kernel revision

# How long one text may be at most that the model reads.
preload_models--item--max_tokens = Longest text (tokens)

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
preload_models--item--max_tokens---older = Context limit

# The oldest driver of a graphics card by NVIDIA that is enough. CUDA is a name.
preload_models--item--minimum_cuda_driver_api = Minimum CUDA driver

# The oldest generation of graphics cards by NVIDIA that is enough. NVIDIA calls it “compute capability”.
preload_models--item--minimum_device_cc = Minimum CUDA compute capability

# Model identifier; if omitted, derived from the engine and list position.
preload_models--item--model_id = Model ID

# Where the file of the model is.
preload_models--item--model_path = Model path

# Whether all vectors get the same length. A vector is the row of numbers that stands for a text.
preload_models--item--normalize = Normalize vectors

# How many vectors become one. Experts say “pooling” in most languages.
preload_models--item--pooling = Pooling

# Manifest profile; required for embedding and reranking preloads.
preload_models--item--profile = Profile

# This setting has no effect and is kept so that existing settings files stay valid.
preload_models--item--prompt_template = Prompt template

# For which generation of graphics cards by NVIDIA the model’s programs are made. CUDA and PTX are names.
preload_models--item--ptx_virtual_arch = CUDA PTX architecture

# How much smaller the numbers of the model were made to save room.
preload_models--item--quant = Quantization

# Model task; if omitted, inferred from the engine.
preload_models--item--task = Task

# Where the file is that says how a text is cut into tokens.
preload_models--item--tokenizer_path = Tokenizer path

# Where the program is that computes the model.
preload_models--item--worker_bin = Program that runs the model

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
preload_models--item--worker_bin---older = Worker executable

# Where the program that computes the model keeps files that it needs only for a while.
preload_models--item--worker_runtime_dir = Folder for the program’s temporary files

# The name in versions of Local AI Engine from before 2 January 2027. Remove it when nobody has such a version any more.
preload_models--item--worker_runtime_dir---older = Worker runtime folder

# Heading for how speech is turned into text on this computer.
speech = Speech to text

# Whether the model that turns speech into text stays in the RAM all the time, so that a voice message never waits for it.
speech--keep_loaded = Keep the speech model loaded
