use laravel::broadcast::Channels;

pub fn routes(channel: &mut Channels) {
    channel.private("cms.editorial", async || true);
}
