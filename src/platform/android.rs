use std::{
    ffi::c_void,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Mutex, PoisonError},
    thread,
    time::Duration,
};

use jni::{
    Env, JavaVM, jni_sig, jni_str,
    objects::{JObject, JString, JValue, LoaderContext},
};
use tokio::sync::oneshot;

use crate::{
    backend::{Backend, BackendFuture, ReviewDone},
    error::{ErrorKind, InAppReviewError},
    options::StoreListingOptions,
};

pub(crate) struct NativeBackend;

const POLL: Duration = Duration::from_millis(200);

const STACK: usize = 8 * 1024 * 1024;

static PROBE: Mutex<()> = Mutex::new(());

struct BorrowedActivity(*mut c_void);
// SAFETY: the raw pointer is the host's Java global reference, which outlives this borrow.
unsafe impl Send for BorrowedActivity {}

impl BorrowedActivity {
    fn raw(self) -> *mut c_void {
        self.0
    }
}

impl From<jni::errors::Error> for InAppReviewError {
    fn from(_: jni::errors::Error) -> Self {
        InAppReviewError::new(ErrorKind::Backend)
    }
}

fn clearing<'local, T>(
    env: &mut Env<'local>,
    call: impl FnOnce(&mut Env<'local>) -> jni::errors::Result<T>,
) -> jni::errors::Result<T> {
    let answer = call(&mut *env);
    if answer.is_err() && env.exception_check() {
        env.exception_clear();
    }
    answer
}

fn installed() -> Option<(JavaVM, *mut c_void)> {
    let _hold = PROBE.lock().unwrap_or_else(PoisonError::into_inner);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let probe = catch_unwind(AssertUnwindSafe(ndk_context::android_context));
    std::panic::set_hook(previous);
    let context = probe.ok()?;
    if context.vm().is_null() || context.context().is_null() {
        return None;
    }
    // SAFETY: ndk-context hands over the process's own VM, which outlives every caller.
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) };
    Some((vm, context.context()))
}

fn host_context<'local>(env: &mut Env<'local>, raw: *mut c_void) -> JObject<'local> {
    // SAFETY: the host-installed reference outlives this borrow; see `BorrowedActivity`.
    unsafe { JObject::from_raw(env, raw.cast()) }
}

fn create_manager<'local>(
    env: &mut Env<'local>,
    context: &JObject<'_>,
) -> Result<JObject<'local>, InAppReviewError> {
    let factory = clearing(env, |env| {
        LoaderContext::FromObject(context).load_class(
            env,
            jni_str!("com.google.android.play.core.review.ReviewManagerFactory"),
            false,
        )
    })
    .map_err(|_| InAppReviewError::new(ErrorKind::NotAvailable))?;
    let manager = clearing(env, |env| {
        env.call_static_method(
            &factory,
            jni_str!("create"),
            jni_sig!(
                "(Landroid/content/Context;)Lcom/google/android/play/core/review/ReviewManager;"
            ),
            &[JValue::Object(context)],
        )
    })
    .map_err(|_| InAppReviewError::new(ErrorKind::NotAvailable))?
    .l()?;
    Ok(manager)
}

fn request_flow<'local>(
    env: &mut Env<'local>,
    manager: &JObject<'_>,
) -> Result<JObject<'local>, InAppReviewError> {
    let task = clearing(env, |env| {
        env.call_method(
            manager,
            jni_str!("requestReviewFlow"),
            jni_sig!("()Lcom/google/android/gms/tasks/Task;"),
            &[],
        )
    })
    .map_err(|_| InAppReviewError::new(ErrorKind::NotAvailable))?
    .l()?;
    Ok(task)
}

fn launch_flow<'local>(
    env: &mut Env<'local>,
    manager: &JObject<'_>,
    activity: &JObject<'_>,
    info: &JObject<'_>,
) -> Result<JObject<'local>, InAppReviewError> {
    let task = clearing(env, |env| {
        env.call_method(
            manager,
            jni_str!("launchReviewFlow"),
            jni_sig!("(Landroid/app/Activity;Lcom/google/android/play/core/review/ReviewInfo;)Lcom/google/android/gms/tasks/Task;"),
            &[JValue::Object(activity), JValue::Object(info)],
        )
    })?
    .l()?;
    Ok(task)
}

fn review_info<'local>(
    env: &mut Env<'local>,
    task: &JObject<'_>,
) -> Result<JObject<'local>, InAppReviewError> {
    let info = clearing(env, |env| {
        env.call_method(
            task,
            jni_str!("getResult"),
            jni_sig!("()Ljava/lang/Object;"),
            &[],
        )
    })?
    .l()?;
    Ok(info)
}

fn is_complete(env: &mut Env<'_>, task: &JObject<'_>) -> Result<bool, InAppReviewError> {
    let answer = clearing(env, |env| {
        env.call_method(task, jni_str!("isComplete"), jni_sig!("()Z"), &[])
    })?;
    Ok(answer.z()?)
}

fn is_successful(env: &mut Env<'_>, task: &JObject<'_>) -> Result<bool, InAppReviewError> {
    let answer = clearing(env, |env| {
        env.call_method(task, jni_str!("isSuccessful"), jni_sig!("()Z"), &[])
    })?;
    Ok(answer.z()?)
}

fn wait_for(env: &mut Env<'_>, task: &JObject<'_>) -> Result<(), InAppReviewError> {
    while !is_complete(env, task)? {
        thread::sleep(POLL);
    }
    Ok(())
}

fn available(env: &mut Env<'_>, raw: *mut c_void) -> Result<bool, InAppReviewError> {
    let context = host_context(env, raw);
    let Ok(manager) = create_manager(env, &context) else {
        return Ok(false);
    };
    let Ok(task) = request_flow(env, &manager) else {
        return Ok(false);
    };
    wait_for(env, &task)?;
    is_successful(env, &task)
}

fn flow(env: &mut Env<'_>, raw: *mut c_void) -> Result<bool, InAppReviewError> {
    let context = host_context(env, raw);
    let manager = create_manager(env, &context)?;
    let request = request_flow(env, &manager)?;
    wait_for(env, &request)?;
    if !is_successful(env, &request)? {
        return Err(InAppReviewError::new(ErrorKind::NotAvailable));
    }
    let info = review_info(env, &request)?;
    let launch = launch_flow(env, &manager, &context, &info)?;
    wait_for(env, &launch)?;
    if !is_successful(env, &launch)? {
        return Err(InAppReviewError::new(ErrorKind::Backend));
    }
    Ok(true)
}

fn listing(env: &mut Env<'_>, raw: *mut c_void) -> Result<Option<String>, InAppReviewError> {
    let context = host_context(env, raw);
    let name = clearing(env, |env| {
        env.call_method(
            &context,
            jni_str!("getPackageName"),
            jni_sig!("()Ljava/lang/String;"),
            &[],
        )
    })?
    .l()?;
    let name: JString = env.cast_local::<JString>(name)?;
    let package = name.try_to_string(env)?.trim().to_owned();
    Ok((!package.is_empty())
        .then(|| format!("https://play.google.com/store/apps/details?id={package}")))
}

impl Backend for NativeBackend {
    fn is_available(&self) -> BackendFuture<'_, Result<bool, InAppReviewError>> {
        Box::pin(async move {
            let Some((vm, activity)) = installed() else {
                return Err(InAppReviewError::new(ErrorKind::Backend));
            };
            let (sender, receiver) = oneshot::channel::<Result<bool, InAppReviewError>>();
            let activity = BorrowedActivity(activity);
            let asked = thread::Builder::new()
                .name("nsh-in-app-review-probe".into())
                .stack_size(STACK)
                .spawn(move || {
                    let answer =
                        vm.attach_current_thread(move |env| available(env, activity.raw()));
                    let _ = sender.send(answer);
                });
            match asked {
                Ok(_) => match receiver.await {
                    Ok(answer) => answer,
                    Err(_) => Err(InAppReviewError::new(ErrorKind::Backend)),
                },
                Err(_) => Err(InAppReviewError::new(ErrorKind::Backend)),
            }
        })
    }

    fn start_review(&self, done: ReviewDone) -> Result<(), InAppReviewError> {
        let Some((vm, activity)) = installed() else {
            return Err(InAppReviewError::new(ErrorKind::Backend));
        };
        let activity = BorrowedActivity(activity);
        thread::Builder::new()
            .name("nsh-in-app-review".into())
            .stack_size(STACK)
            .spawn(move || {
                let answer = catch_unwind(AssertUnwindSafe(move || {
                    vm.attach_current_thread(move |env| flow(env, activity.raw()))
                }))
                .unwrap_or_else(|_| Err(InAppReviewError::new(ErrorKind::Backend)));
                done(answer);
            })
            .map(|_| ())
            .map_err(|_| InAppReviewError::new(ErrorKind::Backend))
    }

    fn store_listing_url(
        &self,
        _options: &StoreListingOptions,
    ) -> Result<String, InAppReviewError> {
        let built = installed().and_then(|(vm, activity)| {
            vm.attach_current_thread(move |env| listing(env, activity))
                .ok()
                .flatten()
        });
        built.ok_or_else(|| InAppReviewError::new(ErrorKind::InvalidArgument))
    }
}
