#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::ProxyOptions;
#[cfg(feature = "unstable-todo")]
use crate::Refspec;
#[cfg(feature = "unstable-todo")]
use crate::RemoteCallbacks;

#[cfg(feature = "unstable-todo")]
/// A structure representing a [remote][1] of a git repository.
///
/// [1]: http://git-scm.com/book/en/Git-Basics-Working-with-Remotes
///
/// The remote is used to manage fetches and pushes as well as refspecs.
#[derive(Clone)]
pub struct Remote {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Remote {
    #[cfg(feature = "unstable-todo")]
    /// Ensure the remote name is well-formed.
    pub fn is_valid_name(remote_name: &str) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a detached remote
    ///
    /// Create a remote with the given URL in-memory. You can use this
    /// when you have a URL instead of a remote's name.
    /// Contrasted with an anonymous remote, a detached remote will not
    /// consider any repo configuration values.
    pub fn create_detached<S: Into<crate::BString>>(url: S) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's name.
    ///
    /// Returns `Ok(None)` if this remote has not yet been named.
    pub fn name(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's name, in bytes.
    ///
    /// Returns `None` if this remote has not yet been named
    pub fn name_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's URL.
    pub fn url(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's URL as a byte array.
    pub fn url_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's pushurl.
    ///
    /// Returns `Ok(None)` if no special url for pushing is set.
    pub fn pushurl(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's pushurl as a byte array.
    ///
    /// Returns `None` if no special url for pushing is set.
    pub fn pushurl_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's default branch.
    ///
    /// The remote (or more exactly its transport) must have connected to the
    /// remote repository. This default branch is available as soon as the
    /// connection to the remote is initiated and it remains available after
    /// disconnecting.
    pub fn default_branch(&self) -> Result<crate::BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's object format (hash algorithm).
    ///
    /// The remote (or more exactly its transport) must have connected to the
    /// remote repository. The format is available as soon as the connection to
    /// the remote is initiated and it remains available after disconnecting.
    pub fn object_format(&self) -> Result<crate::ObjectFormat, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Open a connection to a remote.
    pub fn connect(&mut self, dir: crate::Direction) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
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

    #[cfg(feature = "unstable-todo")]
    /// Check whether the remote is connected
    pub fn connected(&mut self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Disconnect from the remote
    pub fn disconnect(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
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

    #[cfg(feature = "unstable-todo")]
    /// Cancel the operation
    ///
    /// At certain points in its operation, the network code checks whether the
    /// operation has been canceled and if so stops the operation.
    pub fn stop(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the number of refspecs for a remote
    pub fn refspecs(&self) -> Refspecs {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the `nth` refspec from this remote.
    ///
    /// The `refspecs` iterator can be used to iterate over all refspecs.
    pub fn get_refspec(&self, i: usize) -> Option<Refspec> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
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

    #[cfg(feature = "unstable-todo")]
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

    #[cfg(feature = "unstable-todo")]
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

    #[cfg(feature = "unstable-todo")]
    /// Get the statistics structure that is filled in by the fetch operation.
    pub fn stats(&self) -> crate::Progress {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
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

    #[cfg(feature = "unstable-todo")]
    /// Prune tracking refs that are no longer present on remote
    pub fn prune(&mut self, callbacks: Option<RemoteCallbacks<'_>>) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's list of fetch refspecs
    pub fn fetch_refspecs(&self) -> Result<Vec<crate::BString>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's list of push refspecs
    pub fn push_refspecs(&self) -> Result<Vec<crate::BString>, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// An iterator over the refspecs that a remote contains.
pub struct Refspecs {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Iterator for Refspecs {
    type Item = Refspec;

    fn next(&mut self) -> Option<Refspec> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl DoubleEndedIterator for Refspecs {
    fn next_back(&mut self) -> Option<Refspec> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::iter::FusedIterator for Refspecs {}

#[cfg(feature = "unstable-todo")]
impl ExactSizeIterator for Refspecs {}

#[cfg(feature = "unstable-todo")]
/// Description of a reference advertised by a remote server, given out on calls
/// to `list`.
pub struct RemoteHead {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl RemoteHead {
    #[cfg(feature = "unstable-todo")]
    /// Flag if this is available locally.
    pub fn is_local(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    pub fn oid(&self) -> crate::Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    pub fn loid(&self) -> crate::Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    pub fn name(&self) -> &str {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    pub fn symref_target(&self) -> Option<&str> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Options which can be specified to various fetch operations.
#[derive(Default)]
pub struct FetchOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> FetchOptions<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new blank set of fetch options
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the callbacks to use for the fetch operation.
    pub fn remote_callbacks(&mut self, cbs: RemoteCallbacks<'cb>) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the proxy options to use for the fetch operation.
    pub fn proxy_options(&mut self, opts: ProxyOptions) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set whether to perform a prune after the fetch.
    pub fn prune(&mut self, prune: crate::FetchPrune) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set whether to write the results to `FETCH_HEAD`.
    ///
    /// Defaults to `true`.
    pub fn update_fetchhead(&mut self, update: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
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
    #[cfg(feature = "unstable-todo")]
    pub fn depth(&mut self, depth: i32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set how to behave regarding tags on the remote, such as auto-downloading
    /// tags for objects we're downloading or downloading all of them.
    ///
    /// The default is to auto-follow tags.
    pub fn download_tags(&mut self, opt: crate::AutotagOption) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set remote redirection settings; whether redirects to another host are
    /// permitted.
    ///
    /// By default, git will follow a redirect on the initial request
    /// (`/info/refs`), but not subsequent requests.
    pub fn follow_redirects(&mut self, redirect: RemoteRedirect) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set extra headers for this fetch operation.
    pub fn custom_headers(&mut self, custom_headers: &[&str]) -> &mut Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Options to control the behavior of a git push.
#[derive(Default)]
pub struct PushOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> PushOptions<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new blank set of push options
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the callbacks to use for the push operation.
    pub fn remote_callbacks(&mut self, cbs: RemoteCallbacks<'cb>) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the proxy options to use for the push operation.
    pub fn proxy_options(&mut self, opts: ProxyOptions) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// If the transport being used to push to the remote requires the creation
    /// of a pack file, this controls the number of worker threads used by the
    /// packbuilder when creating that pack file to be sent to the remote.
    ///
    /// if set to 0 the packbuilder will auto-detect the number of threads to
    /// create, and the default value is 1.
    pub fn packbuilder_parallelism(&mut self, parallel: u32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set remote redirection settings; whether redirects to another host are
    /// permitted.
    ///
    /// By default, git will follow a redirect on the initial request
    /// (`/info/refs`), but not subsequent requests.
    pub fn follow_redirects(&mut self, redirect: RemoteRedirect) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set extra headers for this push operation.
    pub fn custom_headers(&mut self, custom_headers: &[&str]) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set "push options" to deliver to the remote.
    pub fn remote_push_options(&mut self, remote_push_options: &[&str]) -> &mut Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Holds callbacks for a connection to a `Remote`.
pub struct RemoteConnection<'connection, 'cb> {
    _private: std::marker::PhantomData<(&'connection mut Remote, RemoteCallbacks<'cb>)>,
}

#[cfg(feature = "unstable-todo")]
impl<'connection, 'cb> RemoteConnection<'connection, 'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Check whether the remote is (still) connected
    pub fn connected(&mut self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote repository's reference advertisement list.
    ///
    /// This list is available as soon as the connection to
    /// the remote is initiated and it remains available after disconnecting.
    pub fn list(&self) -> Result<&[RemoteHead], Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the remote's default branch.
    ///
    /// This default branch is available as soon as the connection to the remote
    /// is initiated and it remains available after disconnecting.
    pub fn default_branch(&self) -> Result<crate::BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// access remote bound to this connection
    pub fn remote(&mut self) -> &mut Remote {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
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

#[cfg(feature = "unstable-todo")]
impl Default for RemoteRedirect {
    fn default() -> Self {
        todo!()
    }
}
