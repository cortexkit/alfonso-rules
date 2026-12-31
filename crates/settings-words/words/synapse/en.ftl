# The settings of the Local AI Engine: models that run on the person’s own computer. Most of it is for experts, so keep the words that they use.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Direct Apple Neural Engine serving settings.
ane_direct = Apple Neural Engine

# Enable tight packing on the direct ANE lane.
ane_direct--tight_packing = Tight packing

# How much room downloaded models may take on the drive.
cache_max_bytes = Model cache size

# Disclose engine-bound observations for the release certification runner only. Not in the pages of settings; only a card shows it.
certify_observation = Certification observations

# Base URL for Hugging Face model downloads.
hf_endpoint = Model download address

# Limits for synchronous model requests.
inline = Direct requests

# Byte budget for in-flight inline requests.
inline--byte_budget = In-flight byte budget

# Inline request deadline in milliseconds.
inline--deadline_ms = Request deadline (ms)

# Estimated inline execution time for admission, in milliseconds.
inline--estimated_execution_ms = Estimated run time (ms)

# How many programs compute direct requests at the same time. A “worker” is such a program here, not an agent.
inline--max_concurrent_workers = Concurrent workers

# Maximum items in one inline request.
inline--max_items = Items per request

# Maximum time to queue an inline request, in milliseconds.
inline--max_queue_ms = Queue wait limit (ms)

# Maximum input tokens in one inline request.
inline--max_tokens = Tokens per request

# Limits and retention for background jobs.
jobs = Background jobs

# How many tokens of a large job are computed before another job gets its turn.
jobs--bulk_quantum_tokens = Bulk scheduling quantum

# Time allowed for job execution, in milliseconds.
jobs--execution_ttl_ms = Run time limit (ms)

# Target size of a job result page, in bytes.
jobs--result_page_bytes = Result page size

# Time to retain completed job results, in milliseconds.
jobs--result_retention_ttl_ms = Result retention (ms)

# Performance and worker logging settings.
log = Logging

# Interval for performance summaries in seconds; zero disables them.
log--perf_interval_secs = Performance summary interval (s)

# How many lines per second such a program may write into the log. A “worker” is a program here, not an agent.
log--worker_forward_lines_per_sec = Worker log lines per second

# Maximum tokens for MicroLLM generation.
microllm_max_tokens = Generation token limit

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

# How much text the model can take at once, in tokens.
preload_models--item--max_tokens = Context limit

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

# Where the program is that computes the model. A “worker” is such a program here, not an agent.
preload_models--item--worker_bin = Worker executable

# The folder with what this program needs. A “worker” is a program here, not an agent.
preload_models--item--worker_runtime_dir = Worker runtime folder
