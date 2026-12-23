//! Browser Web Worker binary entrypoint registering [`GlooTaskWorker`].

use gloo_worker::Registrable;
use gloo_worker_bin::GlooTaskWorker;

fn main() {
    GlooTaskWorker::registrar().register();
}
