use crate::Error;
use crate::ProxyOptions;
use crate::Refspec;
use crate::RemoteCallbacks;

/// A structure representing a [remote][1] of a git repository.
///
/// [1]: http://git-scm.com/book/en/Git-Basics-Working-with-Remotes
///
/// The remote is used to manage fetches and pushes as well as refspecs.
#[derive(Clone)]
pub struct Remote {
    _private: (),
}

impl Remote {
    /// Ensure the remote name is well-formed.
    pub fn is_valid_name(remote_name: &str) -> bool {
        todo!()
    }

    /// Create a detached remote
    ///
    /// Create a remote with the given URL in-memory. You can use this
    /// when you have a URL instead of a remote's name.
    /// Contrasted with an anonymous remote, a detached remote will not
    /// consider any repo configuration values.
    pub fn create_detached<S: Into<crate::BString>>(url: S) -> Result<Self, Error> {
        todo!()
    }

    /// Get the remote's name.
    ///
    /// Returns `Ok(None)` if this remote has not yet been named.
    pub fn name(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    /// Get the remote's name, in bytes.
    ///
    /// Returns `None` if this remote has not yet been named
    pub fn name_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    /// Get the remote's URL.
    pub fn url(&self) -> Result<&str, Error> {
        todo!()
    }

    /// Get the remote's URL as a byte array.
    pub fn url_bytes(&self) -> &crate::BStr {
        todo!()
    }

    /// Get the remote's pushurl.
    ///
    /// Returns `Ok(None)` if no special url for pushing is set.
    pub fn pushurl(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    /// Get the remote's pushurl as a byte array.
    ///
    /// Returns `None` if no special url for pushing is set.
    pub fn pushurl_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    /// Get the remote's default branch.
    ///
    /// The remote (or more exactly its transport) must have connected to the
    /// remote repository. This default branch is available as soon as the
    /// connection to the remote is initiated and it remains available after
    /// disconnecting.
    pub fn default_branch(&self) -> Result<crate::BString, Error> {
        todo!()
    }

    /// Get the remote's object format (hash algorithm).
    ///
    /// The remote (or more exactly its transport) must have connected to the
    /// remote repository. The format is available as soon as the connection to
    /// the remote is initiated and it remains available after disconnecting.
    pub fn object_format(&self) -> Result<crate::ObjectFormat, Error> {
        todo!()
    }

    /// Open a connection to a remote.
    pub fn connect(&mut self, dir: crate::Direction) -> Result<(), Error> {
        todo!()
    }

    /// Open a connection to a remote with callbacks and proxy settings
    ///
    /// Returns a `RemoteConnection` holding the callbacks.
    pub fn connect_auth<'connection, 'cb>(
        &'connection mut self,
        dir: crate::Direction,
        cb: Option<RemoteCallbacks<'cb>>,
        proxy_options: Option<ProxyOptions>,
    ) -> Result<RemoteConnection<'connection, 'cb>, Error> {
        todo!()
    }

    /// Check whether the remote is connected
    pub fn connected(&mut self) -> bool {
        todo!()
    }

    /// Disconnect from the remote
    pub fn disconnect(&mut self) -> Result<(), Error> {
        todo!()
    }

    /// Download and index the packfile
    ///
    /// Connect to the remote if it hasn't been done yet, negotiate with the
    /// remote git which objects are missing, download and index the packfile.
    ///
    /// The .idx file will be created and both it and the packfile with be
    /// renamed to their final name.
    ///
    /// The `specs` argument is a list of refspecs to use for this negotiation
    /// and download. Use an empty array to use the base refspecs.
    pub fn download<Str: AsRef<str>>(
        &mut self,
        specs: &[Str],
        opts: Option<&mut FetchOptions<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    /// Cancel the operation
    ///
    /// At certain points in its operation, the network code checks whether the
    /// operation has been canceled and if so stops the operation.
    pub fn stop(&mut self) -> Result<(), Error> {
        todo!()
    }

    /// Get the number of refspecs for a remote
    pub fn refspecs(&self) -> Refspecs {
        todo!()
    }

    /// Get the `nth` refspec from this remote.
    ///
    /// The `refspecs` iterator can be used to iterate over all refspecs.
    pub fn get_refspec(&self, i: usize) -> Option<Refspec> {
        todo!()
    }

    /// Download new data and update tips
    ///
    /// Convenience function to connect to a remote, download the data,
    /// disconnect and update the remote-tracking branches.
    ///
    /// # Examples
    ///
    /// Example of functionality similar to `git fetch origin main`:
    ///
    /// ```no_run
    /// fn fetch_origin_main(repo: askgit::Repository) -> Result<(), askgit::Error> {
    ///     repo.find_remote("origin")?.fetch(&["main"], None, None)
    /// }
    ///
    /// let repo = askgit::Repository::discover("rust").unwrap();
    /// fetch_origin_main(repo).unwrap();
    /// ```
    pub fn fetch<Str: AsRef<str>>(
        &mut self,
        refspecs: &[Str],
        opts: Option<&mut FetchOptions<'_>>,
        reflog_msg: Option<&str>,
    ) -> Result<(), Error> {
        todo!()
    }

    /// Update the tips to the new state
    pub fn update_tips(
        &mut self,
        callbacks: Option<&mut RemoteCallbacks<'_>>,
        update_flags: crate::RemoteUpdateFlags,
        download_tags: crate::AutotagOption,
        msg: Option<&str>,
    ) -> Result<(), Error> {
        todo!()
    }

    /// Perform a push
    ///
    /// Perform all the steps for a push. If no refspecs are passed then the
    /// configured refspecs will be used.
    ///
    /// Note that you'll likely want to use `RemoteCallbacks` and set
    /// `push_update_reference` to test whether all the references were pushed
    /// successfully.
    pub fn push<Str: AsRef<str>>(
        &mut self,
        refspecs: &[Str],
        opts: Option<&mut PushOptions<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    /// Get the statistics structure that is filled in by the fetch operation.
    pub fn stats(&self) -> crate::Progress {
        todo!()
    }

    /// Get the remote repository's reference advertisement list.
    ///
    /// Get the list of references with which the server responds to a new
    /// connection.
    ///
    /// The remote (or more exactly its transport) must have connected to the
    /// remote repository. This list is available as soon as the connection to
    /// the remote is initiated and it remains available after disconnecting.
    pub fn list(&self) -> Result<&[RemoteHead], Error> {
        todo!()
    }

    /// Prune tracking refs that are no longer present on remote
    pub fn prune(&mut self, callbacks: Option<RemoteCallbacks<'_>>) -> Result<(), Error> {
        todo!()
    }

    /// Get the remote's list of fetch refspecs
    pub fn fetch_refspecs(&self) -> Result<Vec<crate::BString>, Error> {
        todo!()
    }

    /// Get the remote's list of push refspecs
    pub fn push_refspecs(&self) -> Result<Vec<crate::BString>, Error> {
        todo!()
    }
}

/// An iterator over the refspecs that a remote contains.
pub struct Refspecs {
    _private: (),
}

impl Iterator for Refspecs {
    type Item = Refspec;

    fn next(&mut self) -> Option<Refspec> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

impl DoubleEndedIterator for Refspecs {
    fn next_back(&mut self) -> Option<Refspec> {
        todo!()
    }
}

impl std::iter::FusedIterator for Refspecs {}

impl ExactSizeIterator for Refspecs {}

/// Description of a reference advertised by a remote server, given out on calls
/// to `list`.
pub struct RemoteHead {
    _private: (),
}

impl RemoteHead {
    /// Flag if this is available locally.
    pub fn is_local(&self) -> bool {
        todo!()
    }

    pub fn oid(&self) -> crate::Oid {
        todo!()
    }

    pub fn loid(&self) -> crate::Oid {
        todo!()
    }

    pub fn name(&self) -> &str {
        todo!()
    }

    pub fn symref_target(&self) -> Option<&str> {
        todo!()
    }
}

/// Options which can be specified to various fetch operations.
#[derive(Default)]
pub struct FetchOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

impl<'cb> FetchOptions<'cb> {
    /// Creates a new blank set of fetch options
    pub fn new() -> Self {
        todo!()
    }

    /// Set the callbacks to use for the fetch operation.
    pub fn remote_callbacks(&mut self, cbs: RemoteCallbacks<'cb>) -> &mut Self {
        todo!()
    }

    /// Set the proxy options to use for the fetch operation.
    pub fn proxy_options(&mut self, opts: ProxyOptions) -> &mut Self {
        todo!()
    }

    /// Set whether to perform a prune after the fetch.
    pub fn prune(&mut self, prune: crate::FetchPrune) -> &mut Self {
        todo!()
    }

    /// Set whether to write the results to `FETCH_HEAD`.
    ///
    /// Defaults to `true`.
    pub fn update_fetchhead(&mut self, update: bool) -> &mut Self {
        todo!()
    }

    /// Set whether to report unchanged tips in the `update_tips` callback.
    ///
    /// Defaults to `false`.
    pub fn report_unchanged(&mut self, update: bool) -> &mut Self {
        todo!()
    }

    /// Set fetch depth, a value less or equal to 0 is interpreted as pull
    /// everything (effectively the same as not declaring a limit depth).
    // FIXME(blyxyas): We currently don't have a test for shallow functions
    // because libgit2 doesn't support local shallow clones.
    // https://github.com/rust-lang/git2-rs/pull/979#issuecomment-1716299900
    pub fn depth(&mut self, depth: i32) -> &mut Self {
        todo!()
    }

    /// Set how to behave regarding tags on the remote, such as auto-downloading
    /// tags for objects we're downloading or downloading all of them.
    ///
    /// The default is to auto-follow tags.
    pub fn download_tags(&mut self, opt: crate::AutotagOption) -> &mut Self {
        todo!()
    }

    /// Set remote redirection settings; whether redirects to another host are
    /// permitted.
    ///
    /// By default, git will follow a redirect on the initial request
    /// (`/info/refs`), but not subsequent requests.
    pub fn follow_redirects(&mut self, redirect: RemoteRedirect) -> &mut Self {
        todo!()
    }

    /// Set extra headers for this fetch operation.
    pub fn custom_headers(&mut self, custom_headers: &[&str]) -> &mut Self {
        todo!()
    }
}

/// Options to control the behavior of a git push.
#[derive(Default)]
pub struct PushOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

impl<'cb> PushOptions<'cb> {
    /// Creates a new blank set of push options
    pub fn new() -> Self {
        todo!()
    }

    /// Set the callbacks to use for the push operation.
    pub fn remote_callbacks(&mut self, cbs: RemoteCallbacks<'cb>) -> &mut Self {
        todo!()
    }

    /// Set the proxy options to use for the push operation.
    pub fn proxy_options(&mut self, opts: ProxyOptions) -> &mut Self {
        todo!()
    }

    /// If the transport being used to push to the remote requires the creation
    /// of a pack file, this controls the number of worker threads used by the
    /// packbuilder when creating that pack file to be sent to the remote.
    ///
    /// if set to 0 the packbuilder will auto-detect the number of threads to
    /// create, and the default value is 1.
    pub fn packbuilder_parallelism(&mut self, parallel: u32) -> &mut Self {
        todo!()
    }

    /// Set remote redirection settings; whether redirects to another host are
    /// permitted.
    ///
    /// By default, git will follow a redirect on the initial request
    /// (`/info/refs`), but not subsequent requests.
    pub fn follow_redirects(&mut self, redirect: RemoteRedirect) -> &mut Self {
        todo!()
    }

    /// Set extra headers for this push operation.
    pub fn custom_headers(&mut self, custom_headers: &[&str]) -> &mut Self {
        todo!()
    }

    /// Set "push options" to deliver to the remote.
    pub fn remote_push_options(&mut self, remote_push_options: &[&str]) -> &mut Self {
        todo!()
    }
}

/// Holds callbacks for a connection to a `Remote`.
pub struct RemoteConnection<'connection, 'cb> {
    _private: std::marker::PhantomData<(&'connection mut Remote, RemoteCallbacks<'cb>)>,
}

impl<'connection, 'cb> RemoteConnection<'connection, 'cb> {
    /// Check whether the remote is (still) connected
    pub fn connected(&mut self) -> bool {
        todo!()
    }

    /// Get the remote repository's reference advertisement list.
    ///
    /// This list is available as soon as the connection to
    /// the remote is initiated and it remains available after disconnecting.
    pub fn list(&self) -> Result<&[RemoteHead], Error> {
        todo!()
    }

    /// Get the remote's default branch.
    ///
    /// This default branch is available as soon as the connection to the remote
    /// is initiated and it remains available after disconnecting.
    pub fn default_branch(&self) -> Result<crate::BString, Error> {
        todo!()
    }

    /// access remote bound to this connection
    pub fn remote(&mut self) -> &mut Remote {
        todo!()
    }
}

/// Remote redirection settings; whether redirects to another host are
/// permitted.
///
/// By default, git will follow a redirect on the initial request
/// (`/info/refs`), but not subsequent requests.
pub enum RemoteRedirect {
    /// Do not follow any off-site redirects at any stage of the fetch or push.
    None,
    /// Allow off-site redirects only upon the initial request. This is the
    /// default.
    Initial,
    /// Allow redirects at any stage in the fetch or push.
    All,
}

impl Default for RemoteRedirect {
    fn default() -> Self {
        todo!()
    }
}
