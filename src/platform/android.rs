use std::{
    ffi::c_void,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Mutex, PoisonError},
    time::Duration,
};

use jni::{
    Env, JavaVM, jni_sig, jni_str,
    objects::{JClass, JClassLoader, JObject, JString, JValue, LoaderContext},
    refs::Global,
    strings::JNIStr,
};
use nsh_core::element::{blocking, spawn};

use super::outcome::{Finish, on_ui, play_failure, poll_until};
use crate::{
    backend::{Backend, BackendFuture, ReviewDone},
    error::{ErrorKind, InAppReviewError},
    options::StoreListingOptions,
};

pub(crate) struct NativeBackend;

type Held = Global<JObject<'static>>;

const POLL: Duration = Duration::from_millis(100);
const SERVICE_LIMIT: Duration = Duration::from_secs(30);
const PROMPT_LIMIT: Duration = Duration::from_secs(600);

static PROBE: Mutex<()> = Mutex::new(());

struct BorrowedContext(*mut c_void);
// SAFETY: the raw pointer is the host's Java global reference, which outlives this borrow.
unsafe impl Send for BorrowedContext {}

impl BorrowedContext {
    fn raw(self) -> *mut c_void {
        self.0
    }
}

impl From<jni::errors::Error> for InAppReviewError {
    fn from(_: jni::errors::Error) -> Self {
        InAppReviewError::new(ErrorKind::Backend)
    }
}

fn backend_error() -> InAppReviewError {
    InAppReviewError::new(ErrorKind::Backend)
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

fn installed() -> Option<(JavaVM, BorrowedContext)> {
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
    Some((vm, BorrowedContext(context.context())))
}

fn host_context<'local>(env: &mut Env<'local>, raw: *mut c_void) -> JObject<'local> {
    // SAFETY: the host-installed reference outlives this borrow; see `BorrowedContext`.
    unsafe { JObject::from_raw(env, raw.cast()) }
}

fn play_class<'local>(
    env: &mut Env<'local>,
    context: &JObject<'_>,
    name: &JNIStr,
) -> Result<JClass<'local>, InAppReviewError> {
    clearing(env, |env| {
        let loader = env
            .call_method(
                context,
                jni_str!("getClassLoader"),
                jni_sig!("()Ljava/lang/ClassLoader;"),
                &[],
            )?
            .l()?;
        let loader = env.cast_local::<JClassLoader>(loader)?;
        LoaderContext::Loader(&loader).load_class(env, name, false)
    })
    .map_err(|error| {
        log::warn!(
            "com.google.android.play:review is not in the app. Add it with `nsh-native-deps android add com.google.android.play:review:2.0.2`. ({error})"
        );
        InAppReviewError::new(ErrorKind::NotAvailable)
    })
}

fn create_manager<'local>(
    env: &mut Env<'local>,
    context: &JObject<'_>,
) -> Result<JObject<'local>, InAppReviewError> {
    let manager = if cfg!(feature = "fake-review-manager") {
        let class = play_class(
            env,
            context,
            jni_str!("com.google.android.play.core.review.testing.FakeReviewManager"),
        )?;
        clearing(env, |env| {
            env.new_object(
                &class,
                jni_sig!("(Landroid/content/Context;)V"),
                &[JValue::Object(context)],
            )
        })?
    } else {
        let factory = play_class(
            env,
            context,
            jni_str!("com.google.android.play.core.review.ReviewManagerFactory"),
        )?;
        clearing(env, |env| {
            env.call_static_method(
                &factory,
                jni_str!("create"),
                jni_sig!(
                    "(Landroid/content/Context;)Lcom/google/android/play/core/review/ReviewManager;"
                ),
                &[JValue::Object(context)],
            )
        })?
        .l()?
    };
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
    })?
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

fn flag(env: &mut Env<'_>, task: &JObject<'_>, name: &JNIStr) -> Result<bool, InAppReviewError> {
    let answer = clearing(env, |env| env.call_method(task, name, jni_sig!("()Z"), &[]))?;
    Ok(answer.z()?)
}

fn task_error(env: &mut Env<'_>, task: &JObject<'_>) -> InAppReviewError {
    let thrown = clearing(env, |env| {
        env.call_method(
            task,
            jni_str!("getException"),
            jni_sig!("()Ljava/lang/Exception;"),
            &[],
        )?
        .l()
    });
    let Ok(thrown) = thrown else {
        return backend_error();
    };
    if thrown.is_null() {
        return backend_error();
    }
    let text = clearing(env, |env| {
        let text = env
            .call_method(
                &thrown,
                jni_str!("toString"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        env.cast_local::<JString>(text)?.try_to_string(env)
    });
    log::warn!("Play in-app review failed: {}", text.unwrap_or_default());
    let code = clearing(env, |env| {
        env.call_method(&thrown, jni_str!("getErrorCode"), jni_sig!("()I"), &[])?
            .i()
    });
    play_failure(code.ok())
}

fn finished(
    env: &mut Env<'_>,
    task: &JObject<'_>,
    limit: Duration,
) -> Result<bool, InAppReviewError> {
    poll_until(limit, POLL, || flag(env, task, jni_str!("isComplete")))
}

fn requested<'local>(
    env: &mut Env<'local>,
    manager: &JObject<'_>,
) -> Result<JObject<'local>, InAppReviewError> {
    let task = request_flow(env, manager)?;
    if !finished(env, &task, SERVICE_LIMIT)? {
        log::warn!("Play in-app review did not answer in time");
        return Err(backend_error());
    }
    if !flag(env, &task, jni_str!("isSuccessful"))? {
        return Err(task_error(env, &task));
    }
    let info = clearing(env, |env| {
        env.call_method(
            &task,
            jni_str!("getResult"),
            jni_sig!("()Ljava/lang/Object;"),
            &[],
        )
    })?
    .l()?;
    Ok(info)
}

fn available(env: &mut Env<'_>, raw: *mut c_void) -> Result<bool, InAppReviewError> {
    let context = host_context(env, raw);
    let Ok(manager) = create_manager(env, &context) else {
        return Ok(false);
    };
    Ok(requested(env, &manager).is_ok())
}

fn prepare(vm: &JavaVM, context: BorrowedContext) -> Result<(Held, Held), InAppReviewError> {
    vm.attach_current_thread(move |env| {
        let context = host_context(env, context.raw());
        let manager = create_manager(env, &context)?;
        let info = requested(env, &manager)?;
        Ok((env.new_global_ref(&manager)?, env.new_global_ref(&info)?))
    })
}

fn launch(vm: &JavaVM, manager: &Held, info: &Held) -> Result<Held, InAppReviewError> {
    let activity = nsh::with_env(nsh::presenting_activity)
        .map_err(|_| backend_error())?
        .ok_or_else(|| {
            log::warn!("no activity can show the review flow");
            InAppReviewError::new(ErrorKind::Cancelled)
        })?;
    vm.attach_current_thread(|env| {
        // SAFETY: `activity` is a live global reference for the whole of this call.
        let activity = unsafe { JObject::from_raw(env, activity.as_obj().as_raw().cast()) };
        let task = launch_flow(env, manager, &activity, info)?;
        Ok(env.new_global_ref(&task)?)
    })
}

fn complete(vm: &JavaVM, task: &Held) -> Result<bool, InAppReviewError> {
    vm.attach_current_thread(|env| {
        if !finished(env, task, PROMPT_LIMIT)? {
            return Err(InAppReviewError::new(ErrorKind::Cancelled));
        }
        if !flag(env, task, jni_str!("isSuccessful"))? {
            return Err(task_error(env, task));
        }
        Ok(true)
    })
}

async fn off_engine<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, InAppReviewError> + Send + 'static,
) -> Result<T, InAppReviewError> {
    blocking(work)
        .await
        .unwrap_or_else(|_| Err(backend_error()))
}

async fn review(vm: JavaVM, context: BorrowedContext) -> Result<bool, InAppReviewError> {
    let worker = vm.clone();
    let (manager, info) = off_engine(move || prepare(&worker, context)).await?;
    let front = vm.clone();
    let task = on_ui(move || launch(&front, &manager, &info)).await?;
    off_engine(move || complete(&vm, &task)).await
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
            let (vm, context) = installed().ok_or_else(backend_error)?;
            off_engine(move || vm.attach_current_thread(move |env| available(env, context.raw())))
                .await
        })
    }

    fn start_review(&self, done: ReviewDone) -> Result<(), InAppReviewError> {
        let (vm, context) = installed().ok_or_else(backend_error)?;
        let finish = Finish::new(done);
        drop(spawn(async move {
            finish.answer(review(vm, context).await);
        }));
        Ok(())
    }

    fn store_listing_url(
        &self,
        _options: &StoreListingOptions,
    ) -> Result<String, InAppReviewError> {
        let built = installed().and_then(|(vm, context)| {
            vm.attach_current_thread(move |env| listing(env, context.raw()))
                .ok()
                .flatten()
        });
        built.ok_or_else(|| InAppReviewError::new(ErrorKind::InvalidArgument))
    }
}
